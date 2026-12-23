use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::{Rc, Weak};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2_3, ICoreWebView2_8,
    ICoreWebView2_13, ICoreWebView2_19, ICoreWebView2Controller, ICoreWebView2EnvironmentOptions,
    ICoreWebView2Settings4,
};
use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, TrySuspendCompletedHandler,
};
use windows::Win32::Foundation::{E_POINTER, RECT};
use windows::core::{BOOL, HSTRING, Interface, PCWSTR, Result};

use crate::platform::web::edge::events;
use crate::platform::web::edge::pane::Pane;
use crate::platform::web::{Area, Move, News, Trouble};

const TUNING: &str = "--disable-features=SpareRendererForSitePerProcess,msWebOOUI,msPdfOOUI --js-flags=--optimize-for-size --disk-cache-size=104857600";

pub(super) struct Shared {
    pub(super) pane: Pane,
    pub(super) engine: RefCell<Option<Engine>>,
    pub(super) address: RefCell<String>,
    pub(super) area: Cell<Area>,
    pub(super) light: Cell<bool>,
    pub(super) news: RefCell<Vec<News>>,
    pub(super) has_content: Cell<bool>,
    pub(super) has_focus: Cell<bool>,
    wake: Box<dyn Fn()>,
}

impl Shared {
    pub(super) fn new(
        pane: Pane,
        address: &str,
        area: Area,
        light: bool,
        wake: Box<dyn Fn()>,
    ) -> Rc<Self> {
        Rc::new(Self {
            pane,
            engine: RefCell::default(),
            address: RefCell::new(address.to_owned()),
            area: Cell::new(area),
            light: Cell::new(light),
            news: RefCell::default(),
            has_content: Cell::new(false),
            has_focus: Cell::new(false),
            wake,
        })
    }

    pub(super) fn tell(&self, news: News) {
        self.news.borrow_mut().push(news);
        (self.wake)();
    }

    pub(super) fn wake(&self) {
        (self.wake)();
    }
}

pub(super) struct Engine {
    controller: ICoreWebView2Controller,
    view: ICoreWebView2,
}

pub(super) fn start(shared: &Rc<Shared>, folder: &Path) -> Result<()> {
    let options = CoreWebView2EnvironmentOptions::default();
    unsafe { options.set_additional_browser_arguments(TUNING.to_owned()) };
    let waiting = Rc::downgrade(shared);
    let ready = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |outcome, environment| {
            let Some(shared) = waiting.upgrade() else {
                return Ok(());
            };
            let begun = outcome.and_then(|()| {
                let environment = environment.ok_or(E_POINTER)?;
                let ready = when_ready(waiting.clone());
                unsafe { environment.CreateCoreWebView2Controller(shared.pane.window, &ready) }
            });
            if begun.is_err() {
                shared.tell(News::Broken(Trouble::NoEngine));
            }
            begun
        },
    ));
    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &HSTRING::from(folder),
            &ICoreWebView2EnvironmentOptions::from(options),
            &ready,
        )
    }
}

fn when_ready(
    waiting: Weak<Shared>,
) -> webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CreateCoreWebView2ControllerCompletedHandler
{
    CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |outcome, controller| {
        let Some(shared) = waiting.upgrade() else {
            if let Some(controller) = controller {
                unsafe { controller.Close()? };
            }
            return Ok(());
        };
        let engine = outcome
            .and_then(|()| controller.ok_or_else(|| E_POINTER.into()))
            .and_then(|controller| Engine::prepare(controller, &shared));
        match engine {
            Ok(engine) => {
                shared.engine.replace(Some(engine));
                shared.wake();
                Ok(())
            }
            Err(err) => {
                shared.tell(News::Broken(Trouble::NoEngine));
                Err(err)
            }
        }
    }))
}

impl Engine {
    fn prepare(controller: ICoreWebView2Controller, shared: &Rc<Shared>) -> Result<Self> {
        let view = unsafe { controller.CoreWebView2()? };
        let engine = Self { controller, view };
        engine.fill(shared.area.get())?;
        engine.settle()?;
        engine.follow_theme(shared.light.get())?;
        events::listen(&engine.controller, &engine.view, shared)?;
        engine.open(&shared.address.borrow())?;
        Ok(engine)
    }

    fn settle(&self) -> Result<()> {
        unsafe {
            let settings = self.view.Settings()?;
            settings.SetIsStatusBarEnabled(false)?;
            settings.SetIsWebMessageEnabled(false)?;
            settings.SetAreHostObjectsAllowed(false)?;
            if let Ok(settings) = settings.cast::<ICoreWebView2Settings4>() {
                settings.SetIsGeneralAutofillEnabled(false)?;
                settings.SetIsPasswordAutosaveEnabled(false)?;
            }
        }
        Ok(())
    }

    pub(super) fn open(&self, address: &str) -> Result<()> {
        unsafe { self.view.Navigate(&HSTRING::from(address)) }
    }

    pub(super) fn make(&self, step: Move) -> Result<()> {
        unsafe {
            match step {
                Move::Back => self.view.GoBack(),
                Move::Forward => self.view.GoForward(),
                Move::Reload => self.view.Reload(),
                Move::Stop => self.view.Stop(),
            }
        }
    }

    pub(super) fn fill(&self, area: Area) -> Result<()> {
        let inside = RECT {
            left: 0,
            top: 0,
            right: area.right - area.left,
            bottom: area.bottom - area.top,
        };
        unsafe { self.controller.SetBounds(inside) }
    }

    pub(super) fn wake(&self) -> Result<()> {
        unsafe {
            if let Ok(view) = self.view.cast::<ICoreWebView2_19>() {
                view.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL)?;
            }
            self.controller.SetIsVisible(true)
        }
    }

    pub(super) fn look_away(&self) -> Result<()> {
        unsafe { self.controller.SetIsVisible(false) }
    }

    pub(super) fn save_memory(&self) -> Result<()> {
        let low = COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW;
        match self.view.cast::<ICoreWebView2_19>() {
            Ok(view) => unsafe { view.SetMemoryUsageTargetLevel(low) },
            Err(_) => Ok(()),
        }
    }

    pub(super) fn stand_still(&self) -> Result<()> {
        let done = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
        match self.view.cast::<ICoreWebView2_3>() {
            Ok(view) => unsafe { view.TrySuspend(&done) },
            Err(_) => Ok(()),
        }
    }

    pub(super) fn is_heard(&self) -> bool {
        let mut playing = BOOL::default();
        let view = self.view.cast::<ICoreWebView2_8>();
        let asked = view.and_then(|view| unsafe { view.IsDocumentPlayingAudio(&raw mut playing) });
        asked.is_ok() && playing.as_bool()
    }

    pub(super) fn follow_theme(&self, light: bool) -> Result<()> {
        let scheme = if light {
            COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT
        } else {
            COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK
        };
        match self.view.cast::<ICoreWebView2_13>() {
            Ok(view) => unsafe { view.Profile()?.SetPreferredColorScheme(scheme) },
            Err(_) => Ok(()),
        }
    }

    pub(super) fn window_moved(&self) -> Result<()> {
        unsafe { self.controller.NotifyParentWindowPositionChanged() }
    }

    pub(super) fn close(self) {
        let _ = unsafe { self.controller.Close() };
    }
}
