mod events;
mod glimpse;
mod hand;
mod keys;
mod sandbox;
mod stage;

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_int};
use std::path::Path;
use std::{fs, ptr};

use common::PageSeen;

use crate::platform::web::webkit::helper::library::{Library, Object, read, text};
use crate::platform::web::webkit::helper::pane::Pane;
use crate::platform::web::webkit::orders::{Beginning, Filling, Order, Report};
use crate::platform::web::{Move, News, webkit::helper};

const POPUP: c_int = 1;
const PLAIN_TEXT: c_int = 96 * 1024;
const SQLITE: c_int = 1;
const FEW_KEPT: c_int = 0;
const SOME_KEPT: c_int = 2;
const ONLY_THE_TOP: c_int = 1;
const FROM_THE_START: c_int = 0;
const OWN_WORLD: &CStr = c"ferris-code";
const KEEPS_THE_WORLD: &str = ";";

pub struct Page {
    pub library: &'static Library,
    view: Object,
    context: Object,
    frame: Object,
    pane: Pane,
    zoom: f64,
    is_stage: bool,
    pretends: Cell<bool>,
    has_focus: Cell<bool>,
    glimpse: RefCell<Option<PageSeen>>,
}

fn data_in(library: &Library, folder: &Path) -> Object {
    let _ = fs::create_dir_all(folder);
    let kept = text(&folder.display().to_string());
    let quick = text(&folder.join("cache").display().to_string());
    unsafe {
        (library.webkit_website_data_manager_new)(
            c"base-data-directory".as_ptr(),
            kept.as_ptr(),
            c"base-cache-directory".as_ptr(),
            quick.as_ptr(),
            ptr::null::<c_char>(),
        )
    }
}

impl Page {
    pub fn start(library: &'static Library, beginning: Beginning) -> Result<&'static Self, String> {
        let none = ptr::null_mut();
        let end = ptr::null::<c_char>();
        let is_stage = matches!(beginning.filling, Filling::Stage(_));
        unsafe {
            (library.gdk_set_allowed_backends)(c"x11".as_ptr());
            if (library.gtk_init_check)(none, none) == 0 {
                return Err("no screen".into());
            }
            let looks = (library.gtk_settings_get_default)();
            (library.g_object_set)(looks, c"gtk-xft-dpi".as_ptr(), PLAIN_TEXT, end);
        }
        library.follow_theme(beginning.light);
        let data = if is_stage {
            stage::nowhere(library)
        } else {
            data_in(library, &beginning.folder)
        };
        let context = unsafe { (library.webkit_web_context_new_with_website_data_manager)(data) };
        if sandbox::works() {
            unsafe { (library.webkit_web_context_set_sandbox_enabled)(context, 1) };
        }
        if !is_stage {
            let file = text(&beginning.folder.join("cookies").display().to_string());
            unsafe {
                let cookies = (library.webkit_web_context_get_cookie_manager)(context);
                (library.webkit_cookie_manager_set_persistent_storage)(
                    cookies,
                    file.as_ptr(),
                    SQLITE,
                );
            }
        }
        let scripts = unsafe { (library.webkit_user_content_manager_new)() };
        let (view, frame) = unsafe {
            let view = (library.g_object_new)(
                (library.webkit_web_view_get_type)(),
                c"web-context".as_ptr(),
                context,
                c"user-content-manager".as_ptr(),
                scripts,
                end,
            );
            let frame = (library.gtk_window_new)(POPUP);
            (library.gtk_container_add)(frame, view);
            (library.gtk_widget_show)(view);
            (view, frame)
        };
        let pane = Pane::inside(library, frame, beginning.window, beginning.place)?;
        let zoom = pane.scale();
        let page: &'static Self = Box::leak(Box::new(Self {
            library,
            view,
            context,
            frame,
            pane,
            zoom,
            is_stage,
            pretends: Cell::new(false),
            has_focus: Cell::new(false),
            glimpse: RefCell::default(),
        }));
        unsafe { (library.webkit_web_view_set_zoom_level)(view, zoom) };
        page.save_memory(false);
        page.listen();
        match beginning.filling {
            Filling::Site(address) => {
                page.own_world(scripts, KEEPS_THE_WORLD);
                page.follow_the_site();
                page.open(&address);
            }
            Filling::Stage(html) => page.set_the_stage(scripts, &html),
        }
        page.pane.come_up();
        Ok(page)
    }

    fn own_world(&self, scripts: Object, script: &str) {
        let library = self.library;
        let (script, none) = (text(script), ptr::null_mut());
        unsafe {
            let script = (library.webkit_user_script_new_for_world)(
                script.as_ptr(),
                ONLY_THE_TOP,
                FROM_THE_START,
                OWN_WORLD.as_ptr(),
                none,
                none,
            );
            (library.webkit_user_content_manager_add_script)(scripts, script);
        }
    }

    pub fn follow(&'static self, order: Order) {
        match order {
            Order::Open(address) => self.open(&address),
            Order::Tell(message) => self.pass_on(&message),
            Order::Make(step) => self.make(step),
            Order::Stand(place) => self.pane.put(place),
            Order::Show => {
                self.save_memory(false);
                self.pane.show();
            }
            Order::Hide => self.pane.hide(),
            Order::Act(deed) => {
                self.pane.come_up();
                self.act(deed);
            }
            Order::Look {
                most_bytes,
                picture,
            } => {
                self.pane.come_up();
                self.look(most_bytes, picture);
            }
            Order::DoWithoutPicture => self.tell_glimpse(),
            Order::SaveMemory => self.save_memory(true),
            Order::StandStill => self.make(Move::Stop),
            Order::FollowTheme { light } => self.library.follow_theme(light),
            Order::GiveFocusBack => self.pane.give_focus_back(),
        }
    }

    pub fn close(&self) {
        unsafe {
            (self.library.gtk_widget_destroy)(self.frame);
            (self.library.gtk_main_quit)();
        }
    }

    fn open(&self, address: &str) {
        let address = text(address);
        unsafe { (self.library.webkit_web_view_load_uri)(self.view, address.as_ptr()) };
    }

    fn make(&self, step: Move) {
        let library = self.library;
        let step = match step {
            Move::Back => library.webkit_web_view_go_back,
            Move::Forward => library.webkit_web_view_go_forward,
            Move::Reload => library.webkit_web_view_reload,
            Move::Stop => library.webkit_web_view_stop_loading,
        };
        unsafe { step(self.view) };
    }

    fn save_memory(&self, is_wanted: bool) {
        let kept = if is_wanted { FEW_KEPT } else { SOME_KEPT };
        unsafe { (self.library.webkit_web_context_set_cache_model)(self.context, kept) };
    }

    fn address(&self) -> String {
        read(unsafe { (self.library.webkit_web_view_get_uri)(self.view) })
    }

    fn title(&self) -> String {
        read(unsafe { (self.library.webkit_web_view_get_title)(self.view) })
    }

    fn itself(&'static self) -> Object {
        ptr::from_ref(self).cast_mut().cast()
    }

    fn tell(&self, news: News) {
        helper::tell(&Report::News(news));
    }

    fn run(
        &'static self,
        script: &str,
        world: Option<&CStr>,
        then: impl FnOnce(Option<String>) + 'static,
    ) {
        let library = self.library;
        let script = text(script);
        let world = world.map_or(ptr::null(), CStr::as_ptr);
        let (none, nowhere) = (ptr::null_mut(), ptr::null());
        let (ready, then) = Library::once(move |view, outcome| {
            let none = ptr::null_mut();
            let value = unsafe {
                (library.webkit_web_view_evaluate_javascript_finish)(view, outcome, none)
            };
            if value.is_null() {
                return then(None);
            }
            let written = library.take(unsafe { (library.jsc_value_to_json)(value, 0) });
            unsafe { (library.g_object_unref)(value) };
            then(written);
        });
        unsafe {
            (library.webkit_web_view_evaluate_javascript)(
                self.view,
                script.as_ptr(),
                -1,
                world,
                nowhere,
                none,
                ready,
                then,
            );
        }
    }
}
