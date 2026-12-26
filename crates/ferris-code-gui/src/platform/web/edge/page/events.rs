use std::rc::Rc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
    COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY,
    COREWEBVIEW2_PERMISSION_STATE_DENY, COREWEBVIEW2_PROCESS_FAILED_KIND,
    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED, ICoreWebView2, ICoreWebView2_4,
    ICoreWebView2_18, ICoreWebView2Controller,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, ContainsFullScreenElementChangedEventHandler,
    ContentLoadingEventHandler, DocumentTitleChangedEventHandler, DownloadStartingEventHandler,
    FocusChangedEventHandler, HistoryChangedEventHandler, LaunchingExternalUriSchemeEventHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler, ProcessFailedEventHandler,
    SourceChangedEventHandler, take_pwstr,
};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::core::{BOOL, HSTRING, Interface, PWSTR, Result};

use crate::platform::web::edge::engine::Shared;
use crate::platform::web::{News, Trouble, may_open};

pub(in crate::platform::web::edge) fn text(
    read: impl FnOnce(*mut PWSTR) -> Result<()>,
) -> Result<String> {
    let mut text = PWSTR::null();
    read(&raw mut text)?;
    Ok(take_pwstr(text))
}

fn answer(read: impl FnOnce(*mut BOOL) -> Result<()>) -> Result<bool> {
    let mut answer = BOOL::default();
    read(&raw mut answer)?;
    Ok(answer.as_bool())
}

pub(in crate::platform::web::edge) fn listen(
    controller: &ICoreWebView2Controller,
    view: &ICoreWebView2,
    shared: &Rc<Shared>,
) -> Result<()> {
    follow_the_page(view, shared)?;
    follow_the_content(view, shared)?;
    follow_the_focus(controller, shared)?;
    hear_the_escape(controller, shared)?;
    follow_failures(view, shared)?;
    keep_to_the_page(view, shared)
}

fn follow_the_page(view: &ICoreWebView2, shared: &Rc<Shared>) -> Result<()> {
    let mut token = 0;
    let tell = |news: fn(&ICoreWebView2) -> Result<News>| {
        let shared = Rc::downgrade(shared);
        move |view: Option<ICoreWebView2>| {
            if let (Some(shared), Some(view)) = (shared.upgrade(), view) {
                shared.tell(news(&view)?);
            }
            Ok(())
        }
    };
    let address = tell(|view| {
        let address = text(|to| unsafe { view.Source(to) })?;
        Ok(News::Address(address))
    });
    let title = tell(|view| {
        let title = text(|to| unsafe { view.DocumentTitle(to) })?;
        Ok(News::Title(title))
    });
    let moves = tell(|view| {
        Ok(News::Moves {
            back: answer(|to| unsafe { view.CanGoBack(to) })?,
            forward: answer(|to| unsafe { view.CanGoForward(to) })?,
        })
    });
    let title_at_the_end = title.clone();
    let finished = tell(|_| Ok(News::Busy(false)));
    let whole = tell(|view| {
        let whole = answer(|to| unsafe { view.ContainsFullScreenElement(to) })?;
        Ok(News::WholeWindow(whole))
    });
    unsafe {
        view.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |view, _| address(view))),
            &raw mut token,
        )?;
        view.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |view, _| title(view))),
            &raw mut token,
        )?;
        view.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |view, _| moves(view))),
            &raw mut token,
        )?;
        view.add_ContainsFullScreenElementChanged(
            &ContainsFullScreenElementChangedEventHandler::create(Box::new(move |view, _| {
                whole(view)
            })),
            &raw mut token,
        )?;
        view.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |view, _| {
                title_at_the_end(view.clone())?;
                finished(view)
            })),
            &raw mut token,
        )
    }
}

pub(in crate::platform::web::edge) fn follow_the_content(
    view: &ICoreWebView2,
    shared: &Rc<Shared>,
) -> Result<()> {
    let mut token = 0;
    let has_content = Rc::downgrade(shared);
    unsafe {
        view.add_ContentLoading(
            &ContentLoadingEventHandler::create(Box::new(move |_, _| {
                if let Some(shared) = has_content.upgrade() {
                    shared.has_content.set(true);
                    shared.wake();
                }
                Ok(())
            })),
            &raw mut token,
        )
    }
}

pub(in crate::platform::web::edge) fn follow_the_focus(
    controller: &ICoreWebView2Controller,
    shared: &Rc<Shared>,
) -> Result<()> {
    let mut token = 0;
    let focus = |has: bool| {
        let shared = Rc::downgrade(shared);
        FocusChangedEventHandler::create(Box::new(move |_, _| {
            if let Some(shared) = shared.upgrade() {
                shared.has_focus.set(has);
                shared.wake();
            }
            Ok(())
        }))
    };
    unsafe {
        controller.add_GotFocus(&focus(true), &raw mut token)?;
        controller.add_LostFocus(&focus(false), &raw mut token)
    }
}

fn hear_the_escape(controller: &ICoreWebView2Controller, shared: &Rc<Shared>) -> Result<()> {
    let mut token = 0;
    let shared = Rc::downgrade(shared);
    let pressed = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let (Some(shared), Some(args)) = (shared.upgrade(), args) else {
            return Ok(());
        };
        let (mut kind, mut key) = (COREWEBVIEW2_KEY_EVENT_KIND::default(), 0);
        unsafe {
            args.KeyEventKind(&raw mut kind)?;
            args.VirtualKey(&raw mut key)?;
        }
        if kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && key == u32::from(VK_ESCAPE.0) {
            shared.tell(News::Escaped);
        }
        Ok(())
    }));
    unsafe { controller.add_AcceleratorKeyPressed(&pressed, &raw mut token) }
}

fn keep_to_the_page(view: &ICoreWebView2, shared: &Rc<Shared>) -> Result<()> {
    let mut token = 0;
    let (starting, download) = (Rc::downgrade(shared), Rc::downgrade(shared));
    unsafe {
        view.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                let (Some(shared), Some(args)) = (starting.upgrade(), args) else {
                    return Ok(());
                };
                if may_open(&text(|to| args.Uri(to))?) {
                    shared.tell(News::Busy(true));
                    Ok(())
                } else {
                    args.SetCancel(true)
                }
            })),
            &raw mut token,
        )?;
        view.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|view, args| {
                let (Some(view), Some(args)) = (view, args) else {
                    return Ok(());
                };
                args.SetHandled(true)?;
                let address = text(|to| args.Uri(to))?;
                if answer(|to| args.IsUserInitiated(to))? && may_open(&address) {
                    view.Navigate(&HSTRING::from(address))?;
                }
                Ok(())
            })),
            &raw mut token,
        )?;
        view.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                args.PermissionKind(&raw mut kind)?;
                if kind == COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY {
                    return Ok(());
                }
                args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY)
            })),
            &raw mut token,
        )?;
        view.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    args.SetCancel(true)?;
                    args.SetHandled(true)?;
                }
                if let Some(shared) = download.upgrade() {
                    shared.tell(News::DownloadRefused);
                }
                Ok(())
            })),
            &raw mut token,
        )?;
        if let Ok(view) = view.cast::<ICoreWebView2_18>() {
            view.add_LaunchingExternalUriScheme(
                &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| match args {
                    Some(args) => args.SetCancel(true),
                    None => Ok(()),
                })),
                &raw mut token,
            )?;
        }
    }
    Ok(())
}

pub(in crate::platform::web::edge) fn follow_failures(
    view: &ICoreWebView2,
    shared: &Rc<Shared>,
) -> Result<()> {
    let mut token = 0;
    let failed = Rc::downgrade(shared);
    unsafe {
        view.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let (Some(shared), Some(args)) = (failed.upgrade(), args) else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                args.ProcessFailedKind(&raw mut kind)?;
                if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                    || kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                {
                    shared.tell(News::Broken(Trouble::Stopped));
                }
                Ok(())
            })),
            &raw mut token,
        )
    }
}
