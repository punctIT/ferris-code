use ::common::{PlanState, ProviderInfo, ProviderKind, ProviderStatus, ProviderUpdate, SignInStep};
use appcui::prelude::*;

use crate::app::does;
use crate::desk::{Action, Desk, Dialog, Shared};
use crate::dialogs::pages::none;
use crate::dialogs::typing::Field;
use crate::look::{bold, colors, ink};
use crate::panels::Sheet;
use crate::text::width::clean;
use crate::text::{Row, Run};

const KEPT: &str = "Keys are kept in the safe store of your system, never in a file.";
const NAMES: usize = 22;

pub fn list(desk: &Desk, _: usize) -> Vec<Row> {
    let p = colors();
    if desk.store.providers.is_empty() {
        return vec![none("Reading the list…")];
    }
    let row = |info: &ProviderInfo| {
        let (sign, words, tint) = state(info);
        let runs = vec![
            Run::new(format!("{sign} "), ink(tint)),
            Run::new(format!("{:NAMES$}", clean(&info.name)), bold(p.text)),
            Run::new(words, ink(p.muted)),
        ];
        Row::new(runs).doing(Action::Ask(Dialog::Provider(info.kind)))
    };
    let (used, rest): (Vec<_>, Vec<_>) = desk
        .store
        .providers
        .iter()
        .partition(|info| info.has_access());
    let mut rows: Vec<Row> = used.into_iter().map(row).collect();
    if !rows.is_empty() && !rest.is_empty() {
        rows.push(Row::default());
    }
    rows.extend(rest.into_iter().map(row));
    rows.extend([Row::default(), none(KEPT)]);
    rows
}

fn state(info: &ProviderInfo) -> (&'static str, String, Color) {
    let p = colors();
    let is_local = !info.needs_key && info.own.is_none() && info.plan.is_none();
    match (&info.status, &info.plan) {
        _ if !info.enabled => ("○", "Turned off".into(), p.muted),
        (_, Some(plan)) if plan.state == PlanState::SigningIn => {
            ("●", "Finish the sign-in in your browser".into(), p.yellow)
        }
        (_, Some(plan)) if plan.state == PlanState::Out => (
            "○",
            "Sign in with a plan you already pay for".into(),
            p.muted,
        ),
        (ProviderStatus::Checking, _) => ("●", "Checking the connection…".into(), p.secondary),
        (ProviderStatus::Connected { models: 1 }, _) => ("●", "Connected, 1 model".into(), p.green),
        (ProviderStatus::Connected { models }, _) => {
            ("●", format!("Connected, {models} models"), p.green)
        }
        (ProviderStatus::Unreachable(_), _) if is_local => ("○", "Not running".into(), p.muted),
        (ProviderStatus::Unreachable(why), _) => ("!", clean(why), p.yellow),
        (ProviderStatus::Failed(why), _) => ("✗", clean(why), p.red),
        (ProviderStatus::NotConfigured, _) => ("○", "Needs an API key".into(), p.muted),
    }
}

fn status(desk: &Desk, kind: ProviderKind) -> Vec<Row> {
    let p = colors();
    let Some(info) = desk.store.provider(kind) else {
        return Vec::new();
    };
    let (sign, words, tint) = state(info);
    let line = vec![
        Run::new(format!("{sign} "), ink(tint)),
        Run::new(words, ink(p.text)),
    ];
    let mut acts: Vec<(String, Action)> = Vec::new();
    match info.plan.as_ref().map(|plan| &plan.state) {
        Some(PlanState::Out) => {
            let words = format!("Continue with {}", info.name);
            acts.push((words, Action::SignIn(kind, SignInStep::Start)));
        }
        Some(PlanState::SigningIn) => {
            acts.push((
                "Stop waiting".into(),
                Action::SignIn(kind, SignInStep::GiveUp),
            ));
        }
        Some(PlanState::In { .. }) => {
            acts.push(("Sign out".into(), Action::SignIn(kind, SignInStep::Leave)));
        }
        None if info.has_access() => {
            acts.push(("Test connection".into(), Action::TestProvider(kind)));
        }
        None => {}
    }
    if info.key_hint.is_some() {
        acts.push(("Remove the key".into(), Action::ForgetKey(kind)));
    } else if let Some(page) = &info.key_page {
        acts.push(("Get a key".into(), Action::OpenLink(page.clone())));
    }
    let turned = Action::SaveProvider(ProviderUpdate {
        kind,
        enabled: !info.enabled,
        api_key: None,
        base_url: info.base_url.clone(),
    });
    let turn = if info.enabled { "Turn off" } else { "Turn on" };
    acts.push((turn.into(), turned));
    let mut buttons = Vec::new();
    for (words, act) in acts {
        buttons.push(Run::new(format!("[ {words} ]"), ink(p.accent_text)).doing(act));
        buttons.push(Run::new(" ", ink(p.muted)));
    }
    vec![Row::new(line), Row::default(), Row::new(buttons)]
}

#[ModalWindow(
    events = ButtonEvents + WindowEvents,
    response = bool
)]
struct Form {
    desk: Shared,
    kind: ProviderKind,
    key: Handle<Field>,
    address: Handle<Field>,
    save: Handle<Button>,
}

pub fn edit(desk: &Shared, kind: ProviderKind) {
    if let Some(form) = Form::new(desk, kind) {
        form.show();
    }
}

impl Form {
    fn new(desk: &Shared, kind: ProviderKind) -> Option<Self> {
        let info = desk.read().store.provider(kind).cloned()?;
        let has_address = info.plan.is_none() && info.own.is_none();
        let has_fields = info.takes_key || has_address;
        let height = if has_fields { 15 } else { 8 };
        let mut form = Self {
            base: ModalWindow::with_type(
                &clean(&info.name),
                Layout::aligned(Alignment::Center, 74, height),
                window::Flags::None,
                window::Type::Rounded,
                window::Background::Normal,
            ),
            desk: desk.clone(),
            kind,
            key: Handle::None,
            address: Handle::None,
            save: Handle::None,
        };
        if has_address {
            form.add(label!("Address,l:1,t:8,r:1,h:1"));
            let address = Field::new(&info.base_url, layout!("l:1,t:9,r:1,h:1"));
            form.address = form.add(address);
        }
        if has_fields {
            form.save = form.add(button!("&Save,r:13,b:0,w:11,type:flat"));
        }
        form.add(button!("&Close,r:1,b:0,w:11,type:flat"));
        let source = Box::new(move |desk: &Desk, _| status(desk, kind));
        let state = Sheet::inside(desk.clone(), layout!("l:0,t:1,r:0,h:3"), source);
        form.add(state);
        if info.takes_key {
            let about = match &info.key_hint {
                Some(saved) => format!("API key. The saved one is {saved}"),
                None => "API key".to_owned(),
            };
            form.add(Label::new(&about, layout!("l:1,t:5,r:1,h:1")));
            form.key = form.add(Field::secret(layout!("l:1,t:6,r:1,h:1")));
        }
        Some(form)
    }

    fn save(&mut self) {
        let key = self.control(self.key).map(Field::written);
        let address = self.control(self.address).map(Field::written);
        let desk = self.desk.clone();
        let Some(info) = desk.read().store.provider(self.kind).cloned() else {
            return;
        };
        let base_url = match address.as_deref() {
            None => info.base_url,
            Some("") => info.default_url,
            Some(address) => address.to_owned(),
        };
        desk.wish(Action::SaveProvider(ProviderUpdate {
            kind: self.kind,
            enabled: true,
            api_key: key.filter(|key| !key.is_empty()),
            base_url,
        }));
        let key = self.key;
        if let Some(key) = self.control_mut(key) {
            key.clear();
        }
        does(&desk);
    }
}

impl ButtonEvents for Form {
    fn on_pressed(&mut self, handle: Handle<Button>) -> EventProcessStatus {
        if handle == self.save {
            self.save();
        } else {
            self.exit();
        }
        EventProcessStatus::Processed
    }
}

impl WindowEvents for Form {
    fn on_accept(&mut self) {
        self.save();
    }
}
