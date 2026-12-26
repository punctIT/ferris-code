use std::path::PathBuf;
use std::rc::{Rc, Weak};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, ICoreWebView2,
};
use webview2_com::{CapturePreviewCompletedHandler, ExecuteScriptCompletedHandler};
use windows::Win32::System::Com::{STGC_DEFAULT, STGM_CREATE, STGM_SHARE_DENY_NONE, STGM_WRITE};
use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
use windows::core::{HSTRING, Result};

use crate::platform::web::News;
use crate::platform::web::edge::engine::Shared;
use crate::platform::web::edge::page::events::text;
use crate::platform::web::scripts::{OUTLINE, Outline};

const NORMAL_FILE: u32 = 0x80;

impl Shared {
    pub(in crate::platform::web::edge) fn tell_glimpse(&self) {
        if let Some(seen) = self.glimpse.take() {
            self.tell(News::Seen(Some(seen)));
        }
    }
}

fn address_of(view: &ICoreWebView2) -> Result<String> {
    text(|to| unsafe { view.Source(to) })
}

pub(in crate::platform::web::edge) fn look(
    view: &ICoreWebView2,
    shared: &Rc<Shared>,
    most_bytes: u32,
    picture: Option<PathBuf>,
) -> Result<()> {
    let address = address_of(view)?;
    let title = text(|to| unsafe { view.DocumentTitle(to) })?;
    let (waiting, page) = (Rc::downgrade(shared), view.clone());
    let read = ExecuteScriptCompletedHandler::create(Box::new(move |outcome, written| {
        let Some(shared) = waiting.upgrade() else {
            return Ok(());
        };
        let outline = outcome
            .ok()
            .and_then(|()| serde_json::from_str(&written).ok());
        let is_same = address_of(&page).is_ok_and(|now| now == address);
        let Some(outline) = outline.filter(|_: &Outline| is_same) else {
            shared.tell(News::Seen(None));
            return Ok(());
        };
        let seen = outline.of(address.clone(), title.clone());
        shared.glimpse.replace(Some(seen));
        let begun = picture.map(|picture| draw(&page, waiting.clone(), picture));
        if !matches!(begun, Some(Ok(()))) {
            shared.tell_glimpse();
        }
        Ok(())
    }));
    let script = HSTRING::from(format!("{OUTLINE}({most_bytes})"));
    unsafe { view.ExecuteScript(&script, &read) }
}

fn draw(view: &ICoreWebView2, waiting: Weak<Shared>, picture: PathBuf) -> Result<()> {
    let address = address_of(view)?;
    let how = STGM_CREATE | STGM_WRITE | STGM_SHARE_DENY_NONE;
    let path = HSTRING::from(picture.as_path());
    let stream = unsafe { SHCreateStreamOnFileEx(&path, how.0, NORMAL_FILE, true, None)? };
    let (written, page) = (stream.clone(), view.clone());
    let drawn = CapturePreviewCompletedHandler::create(Box::new(move |outcome| {
        let kept = outcome.and_then(|()| unsafe { written.Commit(STGC_DEFAULT) });
        let is_same = address_of(&page).is_ok_and(|now| now == address);
        let Some(shared) = waiting.upgrade() else {
            return Ok(());
        };
        if kept.is_ok()
            && is_same
            && let Some(seen) = shared.glimpse.borrow_mut().as_mut()
        {
            seen.picture = Some(picture.display().to_string());
        }
        shared.tell_glimpse();
        Ok(())
    }));
    let format = COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
    unsafe { view.CapturePreview(format, &stream, &drawn) }
}
