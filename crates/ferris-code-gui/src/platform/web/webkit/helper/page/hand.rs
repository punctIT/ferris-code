use std::ffi::{c_int, c_uint};

use common::{PageDeed, PageScroll};
use serde_json::json;

use crate::platform::web::News;
use crate::platform::web::scripts::{FILL, FIND, Reply, SCROLL};
use crate::platform::web::webkit::helper::library::{Object, text};
use crate::platform::web::webkit::helper::page::keys::{
    Button, ENTER, ENTER_ON_THE_KEYBOARD, FOCUS, Focus, KEY_DOWN, KEY_UP, Key, MOVE, Motion, PRESS,
    RELEASE, Start,
};
use crate::platform::web::webkit::helper::page::{OWN_WORLD, Page};

const HELD: c_uint = 1 << 8;
const LEFT: c_uint = 1;
const A_MOMENT: c_uint = 80;

impl Page {
    pub(super) fn act(&'static self, deed: PageDeed) {
        let (on, text, enter) = match deed {
            PageDeed::Scroll(way) => {
                let down = way == PageScroll::Down;
                return self.ask(&format!("{SCROLL}({down})"), |page, _| page.done(Ok(())));
            }
            PageDeed::Press(on) => (on, None, false),
            PageDeed::Type { on, text, enter } => (on, text, enter),
        };
        let writes = text.is_some() || enter;
        self.pretend(true);
        self.ask(&format!("{FIND}({on}, {writes})"), move |page, found| {
            if !found.by_script {
                page.click(found.x * page.zoom, found.y * page.zoom);
            }
            page.library.after(A_MOMENT, move || match text {
                Some(text) => page.fill(on, &text, enter),
                None => page.end(enter),
            });
        });
    }

    fn ask(&'static self, script: &str, then: impl FnOnce(&'static Self, Reply) + 'static) {
        self.run(script, Some(OWN_WORLD), move |written| {
            match Reply::read(&written.unwrap_or_default()) {
                Ok(reply) => then(self, reply),
                Err(why) => self.done(Err(why)),
            }
        });
    }

    fn fill(&'static self, on: u32, written: &str, enter: bool) {
        let script = format!("{FILL}({on}, {})", json!(written));
        let written = text(written);
        self.ask(&script, move |page, filled| {
            let library = page.library;
            if !filled.is_done {
                unsafe {
                    if written.is_empty() {
                        let away = c"Delete".as_ptr();
                        (library.webkit_web_view_execute_editing_command)(page.view, away);
                    } else {
                        (library.webkit_web_view_execute_editing_command_with_argument)(
                            page.view,
                            c"InsertText".as_ptr(),
                            written.as_ptr(),
                        );
                    }
                }
            }
            page.end(enter);
        });
    }

    fn end(&'static self, enter: bool) {
        if enter {
            self.press_enter();
        }
        self.library.after(A_MOMENT, move || self.done(Ok(())));
    }

    fn done(&self, how: Result<(), String>) {
        self.pretend(false);
        self.tell(News::Acted(how));
    }

    fn window_of(&self, widget: Object) -> Object {
        unsafe {
            let window = (self.library.gtk_widget_get_window)(widget);
            (self.library.g_object_ref)(window)
        }
    }

    fn send<Event>(&self, kind: c_int, of: Object, is_key: bool, fill: impl FnOnce(&mut Event)) {
        let library = self.library;
        unsafe {
            let seat = (library.gdk_display_get_default_seat)((library.gdk_display_get_default)());
            let device = if is_key {
                (library.gdk_seat_get_keyboard)(seat)
            } else {
                (library.gdk_seat_get_pointer)(seat)
            };
            let event = (library.gdk_event_new)(kind);
            let start = &mut *event.cast::<Start>();
            start.window = self.window_of(of);
            start.is_sent = 1;
            fill(&mut *event.cast::<Event>());
            (library.gdk_event_set_device)(event, device);
            (library.gtk_main_do_event)(event);
            (library.gdk_event_free)(event);
        }
    }

    fn click(&self, x: f64, y: f64) {
        self.send(MOVE, self.view, false, |motion: &mut Motion| {
            (motion.x, motion.y) = (x, y);
        });
        for (kind, state) in [(PRESS, 0), (RELEASE, HELD)] {
            self.send(kind, self.view, false, |button: &mut Button| {
                (button.x, button.y) = (x, y);
                button.button = LEFT;
                button.state = state;
            });
        }
    }

    fn press_enter(&self) {
        unsafe { (self.library.gtk_widget_grab_focus)(self.view) };
        for kind in [KEY_DOWN, KEY_UP] {
            self.send(kind, self.frame, true, |key: &mut Key| {
                key.value = ENTER;
                key.code = ENTER_ON_THE_KEYBOARD;
            });
        }
    }

    fn pretend(&self, has: bool) {
        if self.has_focus.get() || self.pretends.replace(has) == has {
            return;
        }
        self.pretends.set(true);
        unsafe { (self.library.gtk_widget_grab_focus)(self.view) };
        self.send(FOCUS, self.frame, true, |focus: &mut Focus| {
            focus.is_in = i16::from(has);
        });
        self.pretends.set(has);
    }
}
