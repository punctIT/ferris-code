use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::ptr;

use libloading::Library as Loaded;

const NAME: &str = "libwebkit2gtk-4.1.so.0";

pub type Object = *mut c_void;
pub type Text = *const c_char;
pub type Handler = unsafe extern "C" fn();
pub type Ready = unsafe extern "C" fn(Object, Object, Object);
pub type Later = unsafe extern "C" fn(Object) -> c_int;

macro_rules! functions {
    ($($name:ident($($given:tt)*) $(-> $out:ty)?;)*) => {
        pub struct Library {
            $(pub $name: unsafe extern "C" fn($($given)*) $(-> $out)?,)*
        }

        impl Library {
            pub fn load() -> Result<&'static Self, String> {
                let loaded = unsafe { Loaded::new(NAME) }.map_err(|err| err.to_string())?;
                let loaded = Box::leak(Box::new(loaded));
                let library = Self {
                    $($name: *unsafe { loaded.get(stringify!($name).as_bytes()) }
                        .map_err(|err| err.to_string())?,)*
                };
                Ok(Box::leak(Box::new(library)))
            }
        }
    };
}

functions! {
    g_free(Object);
    g_object_new(usize, Text, ...) -> Object;
    g_object_ref(Object) -> Object;
    g_object_set(Object, Text, ...);
    g_object_unref(Object);
    g_signal_connect_data(Object, Text, Handler, Object, Object, c_int) -> usize;
    g_timeout_add(c_uint, Later, Object) -> c_uint;

    cairo_surface_destroy(Object);
    cairo_surface_write_to_png(Object, Text) -> c_int;

    gdk_display_get_default() -> Object;
    gdk_display_get_default_seat(Object) -> Object;
    gdk_display_sync(Object);
    gdk_event_free(Object);
    gdk_event_new(c_int) -> Object;
    gdk_event_set_device(Object, Object);
    gdk_seat_get_keyboard(Object) -> Object;
    gdk_seat_get_pointer(Object) -> Object;
    gdk_set_allowed_backends(Text);
    gdk_x11_window_get_xid(Object) -> usize;
    gdk_x11_window_set_frame_sync_enabled(Object, c_int);

    gtk_container_add(Object, Object);
    gtk_init_check(Object, Object) -> c_int;
    gtk_main();
    gtk_main_do_event(Object);
    gtk_main_quit();
    gtk_settings_get_default() -> Object;
    gtk_widget_destroy(Object);
    gtk_widget_get_window(Object) -> Object;
    gtk_widget_grab_focus(Object);
    gtk_widget_hide(Object);
    gtk_widget_realize(Object);
    gtk_widget_show(Object);
    gtk_window_move(Object, c_int, c_int);
    gtk_window_new(c_int) -> Object;
    gtk_window_resize(Object, c_int, c_int);

    jsc_value_to_json(Object, c_uint) -> *mut c_char;
    jsc_value_to_string(Object) -> *mut c_char;

    webkit_cookie_manager_set_persistent_storage(Object, Text, c_int);
    webkit_download_cancel(Object);
    webkit_javascript_result_get_js_value(Object) -> Object;
    webkit_navigation_action_get_request(Object) -> Object;
    webkit_navigation_action_is_user_gesture(Object) -> c_int;
    webkit_navigation_policy_decision_get_navigation_action(Object) -> Object;
    webkit_network_proxy_settings_new(Text, *const Text) -> Object;
    webkit_permission_request_deny(Object);
    webkit_policy_decision_ignore(Object);
    webkit_policy_decision_use(Object);
    webkit_response_policy_decision_is_main_frame_main_resource(Object) -> c_int;
    webkit_response_policy_decision_is_mime_type_supported(Object) -> c_int;
    webkit_uri_request_get_uri(Object) -> Text;
    webkit_user_content_manager_add_script(Object, Object);
    webkit_user_content_manager_new() -> Object;
    webkit_user_content_manager_register_script_message_handler_in_world(
        Object, Text, Text
    ) -> c_int;
    webkit_user_script_new(Text, c_int, c_int, Object, Object) -> Object;
    webkit_user_script_new_for_world(Text, c_int, c_int, Text, Object, Object) -> Object;
    webkit_web_context_get_cookie_manager(Object) -> Object;
    webkit_web_context_new_with_website_data_manager(Object) -> Object;
    webkit_web_context_set_cache_model(Object, c_int);
    webkit_web_context_set_sandbox_enabled(Object, c_int);
    webkit_web_view_can_go_back(Object) -> c_int;
    webkit_web_view_can_go_forward(Object) -> c_int;
    webkit_web_view_evaluate_javascript(
        Object, Text, isize, Text, Text, Object, Ready, Object
    );
    webkit_web_view_evaluate_javascript_finish(Object, Object, Object) -> Object;
    webkit_web_view_execute_editing_command(Object, Text);
    webkit_web_view_execute_editing_command_with_argument(Object, Text, Text);
    webkit_web_view_get_snapshot(Object, c_int, c_uint, Object, Ready, Object);
    webkit_web_view_get_snapshot_finish(Object, Object, Object) -> Object;
    webkit_web_view_get_title(Object) -> Text;
    webkit_web_view_get_type() -> usize;
    webkit_web_view_get_uri(Object) -> Text;
    webkit_web_view_go_back(Object);
    webkit_web_view_go_forward(Object);
    webkit_web_view_is_playing_audio(Object) -> c_int;
    webkit_web_view_load_html(Object, Text, Text);
    webkit_web_view_load_uri(Object, Text);
    webkit_web_view_reload(Object);
    webkit_web_view_set_zoom_level(Object, f64);
    webkit_web_view_stop_loading(Object);
    webkit_website_data_manager_new(Text, ...) -> Object;
    webkit_website_data_manager_new_ephemeral() -> Object;
    webkit_website_data_manager_set_network_proxy_settings(Object, c_int, Object);
}

pub fn text(of: &str) -> CString {
    CString::new(of.replace('\0', "")).unwrap_or_default()
}

pub fn read(text: Text) -> String {
    if text.is_null() {
        return String::new();
    }
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().into_owned()
}

unsafe extern "C" fn finished(source: Object, outcome: Object, then: Object) {
    let then = unsafe { Box::from_raw(then.cast::<Box<dyn FnOnce(Object, Object)>>()) };
    then(source, outcome);
}

unsafe extern "C" fn is_time(then: Object) -> c_int {
    let then = unsafe { Box::from_raw(then.cast::<Box<dyn FnOnce()>>()) };
    then();
    0
}

impl Library {
    pub fn take(&self, text: *mut c_char) -> Option<String> {
        if text.is_null() {
            return None;
        }
        let taken = read(text);
        unsafe { (self.g_free)(text.cast()) };
        Some(taken)
    }

    pub fn once(then: impl FnOnce(Object, Object) + 'static) -> (Ready, Object) {
        let then: Box<dyn FnOnce(Object, Object)> = Box::new(then);
        (finished, Box::into_raw(Box::new(then)).cast())
    }

    pub fn after(&self, milliseconds: c_uint, then: impl FnOnce() + 'static) {
        let then: Box<dyn FnOnce()> = Box::new(then);
        let then = Box::into_raw(Box::new(then)).cast();
        unsafe { (self.g_timeout_add)(milliseconds, is_time, then) };
    }

    pub fn connect(&self, to: Object, signal: &CStr, handler: Handler, with: Object) {
        let none = ptr::null_mut();
        unsafe { (self.g_signal_connect_data)(to, signal.as_ptr(), handler, with, none, 0) };
    }

    pub fn follow_theme(&self, light: bool) {
        let name = c"gtk-application-prefer-dark-theme".as_ptr();
        let end = ptr::null::<c_char>();
        unsafe {
            let settings = (self.gtk_settings_get_default)();
            (self.g_object_set)(settings, name, c_int::from(!light), end);
        }
    }
}
