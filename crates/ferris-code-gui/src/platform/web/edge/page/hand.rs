use std::collections::VecDeque;
use std::rc::{Rc, Weak};

use common::{PageDeed, PageScroll};
use serde_json::{Value, json};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2;
use webview2_com::{CallDevToolsProtocolMethodCompletedHandler, ExecuteScriptCompletedHandler};
use windows::core::{HSTRING, Result};

use crate::platform::web::News;
use crate::platform::web::edge::engine::Shared;
use crate::platform::web::scripts::{FILL, FIND, NOT_DONE, Reply, SCROLL};

const MOUSE: &str = "Input.dispatchMouseEvent";
const KEY: &str = "Input.dispatchKeyEvent";
const WRITE: &str = "Input.insertText";
const FOCUS: &str = "Emulation.setFocusEmulationEnabled";

type Stroke = (&'static str, Value);

#[derive(Clone)]
pub(in crate::platform::web::edge) struct Hand {
    view: ICoreWebView2,
    shared: Weak<Shared>,
    zoom: f64,
}

impl Hand {
    pub(in crate::platform::web::edge) fn on(
        view: &ICoreWebView2,
        shared: &Rc<Shared>,
        zoom: f64,
    ) -> Self {
        Self {
            view: view.clone(),
            shared: Rc::downgrade(shared),
            zoom,
        }
    }

    pub(in crate::platform::web::edge) fn act(self, deed: PageDeed) -> Result<()> {
        let (on, text, enter) = match deed {
            PageDeed::Scroll(way) => {
                let down = way == PageScroll::Down;
                return self.run(&format!("{SCROLL}({down})"), |hand, _| hand.done(Ok(())));
            }
            PageDeed::Press(on) => (on, None, false),
            PageDeed::Type { on, text, enter } => (on, text, enter),
        };
        let writes = text.is_some() || enter;
        self.run(&format!("{FIND}({on}, {writes})"), move |hand, found| {
            let mut strokes = VecDeque::from([(FOCUS, json!({ "enabled": true }))]);
            if !found.by_script {
                strokes.extend(click(found.x * hand.zoom, found.y * hand.zoom));
            }
            hand.strike(strokes, move |hand| match text {
                Some(text) => hand.fill(on, text, enter),
                None => hand.end(enter),
            })
        })
    }

    fn fill(self, on: u32, text: String, enter: bool) -> Result<()> {
        let script = format!("{FILL}({on}, {})", json!(text));
        self.run(&script, move |hand, filled| {
            let written = match (filled.is_done, text.is_empty()) {
                (true, _) => Vec::new(),
                (false, true) => key("Backspace", 8, None).into(),
                (false, false) => vec![(WRITE, json!({ "text": text }))],
            };
            hand.strike(written.into(), move |hand| hand.end(enter))
        })
    }

    fn end(self, enter: bool) -> Result<()> {
        let mut strokes = VecDeque::new();
        if enter {
            strokes.extend(key("Enter", 13, Some("\r")));
        }
        strokes.push_back((FOCUS, json!({ "enabled": false })));
        self.strike(strokes, |hand| hand.done(Ok(())))
    }

    fn done(&self, how: std::result::Result<(), String>) -> Result<()> {
        if let Some(shared) = self.shared.upgrade() {
            shared.tell(News::Acted(how));
        }
        Ok(())
    }

    fn run(
        self,
        script: &str,
        then: impl FnOnce(Self, Reply) -> Result<()> + 'static,
    ) -> Result<()> {
        let view = self.view.clone();
        let heard = ExecuteScriptCompletedHandler::create(Box::new(move |outcome, written| {
            let written = outcome.map_or_else(|_| String::new(), |()| written);
            match Reply::read(&written) {
                Ok(reply) => then(self, reply),
                Err(why) => self.done(Err(why)),
            }
        }));
        unsafe { view.ExecuteScript(&HSTRING::from(script), &heard) }
    }

    fn strike(
        self,
        mut strokes: VecDeque<Stroke>,
        then: impl FnOnce(Self) -> Result<()> + 'static,
    ) -> Result<()> {
        let Some((method, how)) = strokes.pop_front() else {
            return then(self);
        };
        let view = self.view.clone();
        let next: Box<dyn FnOnce(Self) -> Result<()>> = Box::new(then);
        let heard =
            CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |outcome, _| {
                match outcome {
                    Ok(()) => self.strike(strokes, next),
                    Err(_) => self.done(Err(NOT_DONE.into())),
                }
            }));
        let (method, how) = (HSTRING::from(method), HSTRING::from(how.to_string()));
        unsafe { view.CallDevToolsProtocolMethod(&method, &how, &heard) }
    }
}

fn click(x: f64, y: f64) -> [Stroke; 3] {
    let mouse = |kind: &str, buttons: u8| {
        let how = json!({
            "type": kind,
            "x": x,
            "y": y,
            "button": if kind == "mouseMoved" { "none" } else { "left" },
            "buttons": buttons,
            "clickCount": u8::from(kind != "mouseMoved"),
        });
        (MOUSE, how)
    };
    [
        mouse("mouseMoved", 0),
        mouse("mousePressed", 1),
        mouse("mouseReleased", 0),
    ]
}

fn key(name: &str, code: u8, text: Option<&str>) -> [Stroke; 2] {
    let stroke = |kind: &str, text: Option<&str>| {
        let mut how = json!({
            "type": kind,
            "key": name,
            "code": name,
            "windowsVirtualKeyCode": code,
        });
        if let Some(text) = text {
            how["text"] = text.into();
        }
        (KEY, how)
    };
    let down = if text.is_some() {
        "keyDown"
    } else {
        "rawKeyDown"
    };
    [stroke(down, text), stroke("keyUp", None)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_and_a_click_are_whole() {
        let [down, up] = key("Enter", 13, Some("\r"));
        assert_eq!(
            (down.1["type"].as_str(), down.1["text"].as_str()),
            (Some("keyDown"), Some("\r"))
        );
        assert!(up.1["type"] == "keyUp" && up.1["text"].is_null());
        let kinds = click(4.0, 5.5).map(|(_, how)| how["type"].as_str().unwrap().to_owned());
        assert_eq!(kinds, ["mouseMoved", "mousePressed", "mouseReleased"]);
    }
}
