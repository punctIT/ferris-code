use std::ffi::{CStr, c_int, c_uint};
use std::mem::transmute;

use crate::platform::web::webkit::helper;
use crate::platform::web::webkit::helper::library::{Handler, Object, read};
use crate::platform::web::webkit::helper::page::Page;
use crate::platform::web::webkit::helper::page::keys::{ESCAPE, Key, Start};
use crate::platform::web::webkit::orders::Report;
use crate::platform::web::{News, Trouble, may_open};

const NEW_WINDOW: c_uint = 1;
const ANSWER: c_uint = 2;
const BEGUN: c_uint = 0;
const HAS_CONTENT: c_uint = 2;
const DONE: c_uint = 3;
const STAYS_ON_THE_PAGE: [&str; 3] = ["about:", "data:", "blob:"];

type About = unsafe extern "C" fn(Object, Object) -> c_int;
type AboutOne = unsafe extern "C" fn(Object, Object, Object) -> c_int;
type AboutTwo = unsafe extern "C" fn(Object, Object, Object, Object) -> c_int;
type AboutState = unsafe extern "C" fn(Object, c_uint, Object);
type Decision = unsafe extern "C" fn(Object, Object, c_uint, Object) -> c_int;

fn page(page: Object) -> &'static Page {
    unsafe { &*page.cast::<Page>() }
}

fn about(handler: About) -> Handler {
    unsafe { transmute::<About, Handler>(handler) }
}

fn about_one(handler: AboutOne) -> Handler {
    unsafe { transmute::<AboutOne, Handler>(handler) }
}

unsafe extern "C" fn loads(_: Object, state: c_uint, page_: Object) {
    let page = page(page_);
    match state {
        BEGUN => page.tell(News::Busy(true)),
        HAS_CONTENT => {
            helper::tell(&Report::HasContent);
            page.tell_moves();
        }
        DONE => {
            page.tell(News::Busy(false));
            page.tell_moves();
        }
        _ => {}
    }
}

unsafe extern "C" fn has_content(_: Object, state: c_uint, _: Object) {
    if state == HAS_CONTENT {
        helper::tell(&Report::HasContent);
    }
}

unsafe extern "C" fn stops(_: Object, _: c_uint, page_: Object) {
    page(page_).tell(News::Broken(Trouble::Stopped));
}

unsafe extern "C" fn moved(_: Object, _: Object, page_: Object) -> c_int {
    let page = page(page_);
    page.tell(News::Address(page.address()));
    page.tell_moves();
    0
}

unsafe extern "C" fn named(_: Object, _: Object, page_: Object) -> c_int {
    let page = page(page_);
    page.tell(News::Title(page.title()));
    0
}

unsafe extern "C" fn sounds(view: Object, _: Object, page_: Object) -> c_int {
    let is_heard = unsafe { (page(page_).library.webkit_web_view_is_playing_audio)(view) };
    helper::tell(&Report::Heard(is_heard != 0));
    0
}

unsafe extern "C" fn fills_the_window(_: Object, page_: Object) -> c_int {
    page(page_).tell(News::WholeWindow(true));
    1
}

unsafe extern "C" fn leaves_the_window(_: Object, page_: Object) -> c_int {
    page(page_).tell(News::WholeWindow(false));
    1
}

unsafe extern "C" fn wants_more_rights(_: Object, wish: Object, page_: Object) -> c_int {
    unsafe { (page(page_).library.webkit_permission_request_deny)(wish) };
    1
}

unsafe extern "C" fn downloads(_: Object, download: Object, page_: Object) {
    let page = page(page_);
    unsafe { (page.library.webkit_download_cancel)(download) };
    if !page.is_stage {
        page.tell(News::DownloadRefused);
    }
}

unsafe extern "C" fn no_menu(_: Object, _: Object, _: Object, _: Object) -> c_int {
    1
}

unsafe extern "C" fn focuses(_: Object, _: Object, page_: Object) -> c_int {
    page(page_).focused(true);
    0
}

unsafe extern "C" fn loses_focus(_: Object, _: Object, page_: Object) -> c_int {
    page(page_).focused(false);
    0
}

unsafe extern "C" fn is_pressed(_: Object, event: Object, page_: Object) -> c_int {
    let event = unsafe { &*event.cast::<Start>() };
    if event.is_sent == 0 {
        page(page_).pane.take_focus();
    }
    0
}

unsafe extern "C" fn hears_a_key(_: Object, event: Object, page_: Object) -> c_int {
    let key = unsafe { &*event.cast::<Key>() };
    if key.start.is_sent == 0 && key.value == ESCAPE {
        page(page_).tell(News::Escaped);
    }
    0
}

unsafe extern "C" fn decides(_: Object, what: Object, kind: c_uint, page_: Object) -> c_int {
    let page = page(page_);
    let library = page.library;
    let goes_on = if kind == ANSWER {
        page.can_be_shown(what)
    } else {
        let (address, is_wanted) = unsafe {
            let step = (library.webkit_navigation_policy_decision_get_navigation_action)(what);
            let request = (library.webkit_navigation_action_get_request)(step);
            let address = (library.webkit_uri_request_get_uri)(request);
            let is_wanted = (library.webkit_navigation_action_is_user_gesture)(step) != 0;
            (read(address), is_wanted)
        };
        page.may_go(&address, kind == NEW_WINDOW, is_wanted)
    };
    unsafe {
        if goes_on {
            (library.webkit_policy_decision_use)(what);
        } else {
            (library.webkit_policy_decision_ignore)(what);
        }
    }
    1
}

impl Page {
    pub(super) fn listen(&'static self) {
        let itself = self.itself();
        let on = |what: Object, signal: &CStr, handler: Handler| {
            self.library.connect(what, signal, handler, itself);
        };
        let decides = unsafe { transmute::<Decision, Handler>(decides) };
        let stops = unsafe { transmute::<AboutState, Handler>(stops) };
        let downloads = unsafe {
            transmute::<unsafe extern "C" fn(Object, Object, Object), Handler>(downloads)
        };
        on(self.view, c"decide-policy", decides);
        on(self.view, c"web-process-terminated", stops);
        on(
            self.view,
            c"permission-request",
            about_one(wants_more_rights),
        );
        on(self.view, c"button-press-event", about_one(is_pressed));
        on(self.frame, c"focus-in-event", about_one(focuses));
        on(self.frame, c"focus-out-event", about_one(loses_focus));
        on(self.context, c"download-started", downloads);
        if self.is_stage {
            let has_content = unsafe { transmute::<AboutState, Handler>(has_content) };
            let no_menu = unsafe { transmute::<AboutTwo, Handler>(no_menu) };
            on(self.view, c"load-changed", has_content);
            on(self.view, c"context-menu", no_menu);
        }
    }

    pub(super) fn follow_the_site(&'static self) {
        let itself = self.itself();
        let on = |signal: &CStr, handler: Handler| {
            self.library.connect(self.view, signal, handler, itself);
        };
        let loads = unsafe { transmute::<AboutState, Handler>(loads) };
        on(c"load-changed", loads);
        on(c"notify::uri", about_one(moved));
        on(c"notify::title", about_one(named));
        on(c"notify::is-playing-audio", about_one(sounds));
        on(c"enter-fullscreen", about(fills_the_window));
        on(c"leave-fullscreen", about(leaves_the_window));
        on(c"key-press-event", about_one(hears_a_key));
    }

    fn tell_moves(&self) {
        let library = self.library;
        let (back, forward) = unsafe {
            (
                (library.webkit_web_view_can_go_back)(self.view) != 0,
                (library.webkit_web_view_can_go_forward)(self.view) != 0,
            )
        };
        self.tell(News::Moves { back, forward });
    }

    fn focused(&self, has: bool) {
        if !self.pretends.get() {
            self.has_focus.set(has);
            helper::tell(&Report::Focus(has));
        }
    }

    fn may_go(&self, address: &str, is_new_window: bool, is_wanted: bool) -> bool {
        if self.is_stage {
            return !is_new_window && address.starts_with("about:");
        }
        if is_new_window {
            if is_wanted && may_open(address) {
                self.open(address);
            }
            return false;
        }
        may_open(address)
            || STAYS_ON_THE_PAGE
                .iter()
                .any(|start| address.starts_with(start))
    }

    fn can_be_shown(&self, answer: Object) -> bool {
        let library = self.library;
        let (is_known, is_whole) = unsafe {
            (
                (library.webkit_response_policy_decision_is_mime_type_supported)(answer) != 0,
                (library.webkit_response_policy_decision_is_main_frame_main_resource)(answer) != 0,
            )
        };
        if !is_known && is_whole && !self.is_stage {
            self.tell(News::DownloadRefused);
        }
        is_known
    }
}
