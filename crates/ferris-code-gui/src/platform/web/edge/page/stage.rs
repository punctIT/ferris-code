use std::cell::Cell;
use std::rc::Rc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PERMISSION_STATE_DENY, ICoreWebView2, ICoreWebView2_4, ICoreWebView2_18,
    ICoreWebView2Controller, ICoreWebView2Settings3, ICoreWebView2Settings5,
};
use webview2_com::{
    DownloadStartingEventHandler, LaunchingExternalUriSchemeEventHandler,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    PermissionRequestedEventHandler, WebMessageReceivedEventHandler,
};
use windows::core::{Interface, Result};

use crate::platform::web::News;
use crate::platform::web::edge::engine::Shared;
use crate::platform::web::edge::page::events::{
    follow_failures, follow_the_content, follow_the_focus, text,
};

pub(in crate::platform::web::edge) fn listen(
    controller: &ICoreWebView2Controller,
    view: &ICoreWebView2,
    shared: &Rc<Shared>,
) -> Result<()> {
    settle(view)?;
    follow_the_content(view, shared)?;
    follow_the_focus(controller, shared)?;
    follow_failures(view, shared)?;
    hear(view, shared)?;
    keep_inside(view)
}

fn settle(view: &ICoreWebView2) -> Result<()> {
    unsafe {
        let settings = view.Settings()?;
        settings.SetIsWebMessageEnabled(true)?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetIsZoomControlEnabled(false)?;
        if let Ok(settings) = settings.cast::<ICoreWebView2Settings3>() {
            settings.SetAreBrowserAcceleratorKeysEnabled(false)?;
        }
        if let Ok(settings) = settings.cast::<ICoreWebView2Settings5>() {
            settings.SetIsPinchZoomEnabled(false)?;
        }
    }
    Ok(())
}

fn hear(view: &ICoreWebView2, shared: &Rc<Shared>) -> Result<()> {
    let mut token = 0;
    let shared = Rc::downgrade(shared);
    let heard = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        if let (Some(shared), Some(args)) = (shared.upgrade(), args) {
            shared.tell(News::Said(text(|to| unsafe { args.WebMessageAsJson(to) })?));
        }
        Ok(())
    }));
    unsafe { view.add_WebMessageReceived(&heard, &raw mut token) }
}

fn keep_inside(view: &ICoreWebView2) -> Result<()> {
    let mut token = 0;
    let has_begun = Cell::new(false);
    unsafe {
        view.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| match args {
                Some(args) if has_begun.replace(true) => args.SetCancel(true),
                _ => Ok(()),
            })),
            &raw mut token,
        )?;
        view.add_FrameNavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let stays = text(|to| args.Uri(to))?.starts_with("about:");
                args.SetCancel(!stays)
            })),
            &raw mut token,
        )?;
        view.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(|_, args| match args {
                Some(args) => args.SetHandled(true),
                None => Ok(()),
            })),
            &raw mut token,
        )?;
        view.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(|_, args| match args {
                Some(args) => args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY),
                None => Ok(()),
            })),
            &raw mut token,
        )?;
        view.cast::<ICoreWebView2_4>()?.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(|_, args| match args {
                Some(args) => {
                    args.SetCancel(true)?;
                    args.SetHandled(true)
                }
                None => Ok(()),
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
