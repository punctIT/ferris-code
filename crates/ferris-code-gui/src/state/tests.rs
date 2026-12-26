use common::{
    Activity, MessageId, ModelInfo, PermissionMode, ProviderKind, SessionSummary, Sight, Thinking,
};

use super::*;

#[test]
fn every_session_keeps_its_own_choice() {
    let model = |id: &str, available| ModelInfo {
        id: id.into(),
        provider: ProviderKind::Groq,
        name: id.into(),
        short: id.into(),
        available,
        uses_tools: true,
        draws: false,
        note: None,
        thinking: Thinking::Never,
        efforts: Vec::new(),
        sight: Sight::Unknown,
    };
    let session = |id, choice| SessionSummary {
        id: SessionId(id),
        kind: SessionKind::Code,
        title: String::new(),
        pinned: false,
        activity: Activity::Idle,
        workspace: None,
        parent: None,
        aside: false,
        choice,
    };
    let choice = |model: &str, mode| Choice {
        model: model.into(),
        mode,
        thinking: false,
        effort: None,
    };
    let mut store = Store::default();
    store.models = vec![
        model("quick", true),
        model("away", false),
        model("usual", true),
    ];
    store.default_model = "quick".into();
    store.sessions = vec![
        session(1, Some(choice("away", PermissionMode::Plan))),
        session(2, None),
        session(3, Some(choice("gone", PermissionMode::Plan))),
    ];
    let mut ui = UiState::default();
    ui.composer.usual.model = "usual".into();
    let mut seen = |store: &Store, view| {
        ui.navigate(view);
        let choice = ui.choice(store);
        (choice.model, choice.mode)
    };
    let at = |id| View::Session(SessionId(id));
    let ask = PermissionMode::AskBeforeEdits;
    assert_eq!(seen(&store, View::NewSession), ("usual".into(), ask));
    assert_eq!(seen(&store, at(1)), ("away".into(), PermissionMode::Plan));
    assert_eq!(seen(&store, at(2)), ("usual".into(), ask));
    assert_eq!(seen(&store, at(3)), ("usual".into(), PermissionMode::Plan));

    store.choose(SessionId(2), &choice("quick", PermissionMode::Plan));
    assert_eq!(seen(&store, at(2)), ("quick".into(), PermissionMode::Plan));
    assert_eq!(seen(&store, at(1)).0, "away");
    assert_eq!(seen(&store, View::NewSession), ("usual".into(), ask));
    ui.composer.usual.model = "away".into();
    assert_eq!(ui.choice(&store).model, "quick");
}

#[test]
fn history_goes_back_and_forward() {
    let mut ui = UiState::default();
    ui.navigate(View::Session(SessionId(1)));
    ui.navigate(View::Session(SessionId(2)));
    assert_eq!(ui.step_history(false), Some(View::Session(SessionId(1))));
    let greeting = ui.greeting.text();
    assert_eq!(ui.step_history(false), Some(View::NewSession));
    assert_eq!(ui.greeting.text(), greeting);
    assert_eq!(ui.step_history(false), None);
    assert_eq!(ui.step_history(true), Some(View::Session(SessionId(1))));
    ui.navigate(View::Session(SessionId(3)));
    assert!(!ui.can_go_forward());
}

#[test]
fn opening_the_page_you_are_on_changes_nothing() {
    let mut ui = UiState::default();
    let greeting = ui.greeting.text();
    ui.navigate(View::NewSession);
    assert_eq!((ui.greeting.text(), ui.history.len()), (greeting, 1));
    ui.navigate(View::Session(SessionId(1)));
    ui.navigate(View::Session(SessionId(1)));
    assert_eq!(ui.history.len(), 2);
    ui.navigate(View::NewSession);
    assert_ne!(ui.greeting.text(), greeting);
}

#[test]
fn a_deleted_session_leaves_the_history() {
    let session = |id| View::Session(SessionId(id));
    let mut ui = UiState::default();
    for id in [1, 2, 1, 3] {
        ui.navigate(session(id));
    }
    ui.forget(SessionId(1));
    assert_eq!((ui.view, ui.history.len()), (session(3), 3));
    ui.forget(SessionId(3));
    assert_eq!(ui.view, session(2));
    ui.forget(SessionId(2));
    assert_eq!((ui.view, ui.history.len()), (View::NewSession, 1));
    assert!(!ui.can_go_back() && !ui.can_go_forward());
}

#[test]
fn the_agent_to_show_is_the_one_in_the_open_tab() {
    let mut preview = UiState::default().preview;
    let lead = SessionId(1);
    let tab = |kind| PreviewTab {
        session: lead,
        kind,
    };
    assert_eq!(preview.agent_of(lead), None);
    for agent in [2, 3] {
        preview.show(tab(PreviewKind::Agent(SessionId(agent))));
    }
    assert_eq!(preview.agent_of(lead), Some(SessionId(3)));
    assert_eq!(preview.agent_of(SessionId(9)), None);
    preview.close(&tab(PreviewKind::Agent(SessionId(3))));
    assert_eq!(preview.agent_of(lead), Some(SessionId(2)));
    preview.show(tab(PreviewKind::Changes));
    assert_eq!(preview.agent_of(lead), None);
    preview.show(tab(PreviewKind::Agent(SessionId(2))));
    preview.open = false;
    assert_eq!(preview.agent_of(lead), None);
}

#[test]
fn a_new_plan_takes_the_place_of_the_last_one() {
    let mut preview = UiState::default().preview;
    let tab = |session, kind| PreviewTab {
        session: SessionId(session),
        kind,
    };
    let plan = |session, block| {
        let message = MessageId(4);
        tab(session, PreviewKind::Plan(PlanId { message, block }))
    };
    preview.show(plan(2, 0));
    preview.show(plan(1, 0));
    preview.show(tab(1, PreviewKind::Changes));
    preview.show(plan(1, 3));
    let tabs: Vec<_> = preview.tabs_of(SessionId(1)).cloned().collect();
    assert_eq!(tabs, [plan(1, 3), tab(1, PreviewKind::Changes)]);
    assert_eq!(preview.active_of(SessionId(1)), Some(&plan(1, 3)));
    assert_eq!(preview.tabs_of(SessionId(2)).count(), 1);
}

#[test]
fn a_site_lives_as_long_as_its_tab() {
    let mut preview = UiState::default().preview;
    let tab = |session| PreviewTab {
        session: SessionId(session),
        kind: PreviewKind::Site,
    };
    preview.show(tab(1));
    preview.show(tab(2));
    let site = preview.sites.get_mut(&SessionId(1)).unwrap();
    assert!(std::mem::take(&mut site.choose_typed));
    site.go_to("https://example.com/".into());
    preview.show(tab(1));
    assert_eq!(preview.tabs_of(SessionId(1)).count(), 1);
    let site = &preview.sites[&SessionId(1)];
    assert!(site.address == "https://example.com/" && !site.choose_typed);
    preview.close(&tab(1));
    assert!(!preview.sites.contains_key(&SessionId(1)));
    preview.forget(SessionId(2));
    assert!(preview.sites.is_empty());
}

#[test]
fn the_details_make_room_when_the_preview_opens() {
    let mut ui = UiState::default();
    let tab = |kind| PreviewTab {
        session: SessionId(1),
        kind,
    };
    assert!(ui.details.open);
    ui.show_preview(tab(PreviewKind::Site));
    assert!(!ui.details.open && ui.preview.open);
    ui.details.open = true;
    ui.show_preview(tab(PreviewKind::Changes));
    assert!(ui.details.open);
    ui.preview.open = false;
    ui.show_preview(tab(PreviewKind::Site));
    assert!(!ui.details.open);
}

#[test]
fn preview_tabs_open_and_close() {
    let mut ui = UiState::default();
    let s = SessionId(1);
    let tab = |kind| PreviewTab { session: s, kind };
    ui.preview.show(tab(PreviewKind::Changes));
    ui.preview.show(tab(PreviewKind::File("a.rs".into())));
    ui.preview.show(tab(PreviewKind::File("b.rs".into())));
    ui.preview.show(tab(PreviewKind::File("a.rs".into())));
    assert_eq!(ui.preview.tabs.len(), 3);
    assert_eq!(
        ui.preview.active_of(s),
        Some(&tab(PreviewKind::File("a.rs".into())))
    );
    ui.preview.close(&tab(PreviewKind::File("a.rs".into())));
    assert_eq!(
        ui.preview.active_of(s),
        Some(&tab(PreviewKind::File("b.rs".into())))
    );
    assert_eq!(ui.preview.active_of(SessionId(2)), None);
    ui.preview.close(&tab(PreviewKind::File("b.rs".into())));
    ui.preview.close(&tab(PreviewKind::Changes));
    assert!(!ui.preview.open);
}

#[test]
fn a_side_chat_takes_the_place_of_the_last_one_and_goes_with_its_session() {
    let mut preview = UiState::default().preview;
    let session = SessionId(1);
    let aside = |id| PreviewTab {
        session,
        kind: PreviewKind::Aside(SessionId(id)),
    };
    for id in [2, 3] {
        preview.show(aside(id));
    }
    assert_eq!(preview.tabs, [aside(3)]);
    assert_eq!(preview.agent_of(session), Some(SessionId(3)));
    preview.forget(SessionId(3));
    assert!(preview.tabs.is_empty() && !preview.open);
}

#[test]
fn only_the_files_of_the_open_tabs_are_kept() {
    let mut preview = UiState::default().preview;
    let tab = |session, kind| PreviewTab {
        session: SessionId(session),
        kind,
    };
    let (first, second) = (SessionId(1), SessionId(2));
    let read = tab(1, PreviewKind::File("a.rs".into()));
    preview.show(read.clone());
    preview.show(tab(1, PreviewKind::Board));
    let board = preview.boards.get_mut(&first).unwrap();
    board.add_guest("page.html");
    let needs = |preview: &PreviewState, path: &str, shown| preview.needs_file(first, path, shown);
    for path in ["a.rs", "page.html"] {
        assert!(needs(&preview, path, Some(first)));
        assert!(!needs(&preview, path, Some(second)));
        assert!(!needs(&preview, path, None));
        assert!(!preview.needs_file(second, path, Some(second)));
    }
    assert!(!needs(&preview, "b.rs", Some(first)));
    preview.close(&read);
    assert!(!needs(&preview, "a.rs", Some(first)));
}
