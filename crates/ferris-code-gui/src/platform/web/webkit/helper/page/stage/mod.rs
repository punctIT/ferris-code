use std::ffi::c_int;
use std::mem::transmute;
use std::ptr;

use crate::platform::web::News;
use crate::platform::web::webkit::helper::library::{Handler, Library, Object, text};
use crate::platform::web::webkit::helper::page::{FROM_THE_START, ONLY_THE_TOP, OWN_WORLD, Page};

const OWN_PROXY: c_int = 2;
const TO_NOWHERE: &str = "http://0.0.0.0:1";
const SHIM: &str = include_str!("shim.js");
const BRIDGE: &str = include_str!("bridge.js");

pub(super) fn nowhere(library: &Library) -> Object {
    let proxy = text(TO_NOWHERE);
    unsafe {
        let data = (library.webkit_website_data_manager_new_ephemeral)();
        let proxy = (library.webkit_network_proxy_settings_new)(proxy.as_ptr(), ptr::null());
        (library.webkit_website_data_manager_set_network_proxy_settings)(data, OWN_PROXY, proxy);
        data
    }
}

type Said = unsafe extern "C" fn(Object, Object, Object);

unsafe extern "C" fn said(_: Object, what: Object, page: Object) {
    let page: &'static Page = unsafe { &*page.cast::<Page>() };
    let library = page.library;
    let what = unsafe {
        let value = (library.webkit_javascript_result_get_js_value)(what);
        library.take((library.jsc_value_to_string)(value))
    };
    if let Some(what) = what {
        page.tell(News::Said(what));
    }
}

impl Page {
    pub(super) fn set_the_stage(&'static self, scripts: Object, html: &str) {
        let library = self.library;
        self.own_world(scripts, BRIDGE);
        let shim = text(SHIM);
        let none = ptr::null_mut();
        unsafe {
            let shim = (library.webkit_user_script_new)(
                shim.as_ptr(),
                ONLY_THE_TOP,
                FROM_THE_START,
                none,
                none,
            );
            (library.webkit_user_content_manager_add_script)(scripts, shim);
            (library.webkit_user_content_manager_register_script_message_handler_in_world)(
                scripts,
                c"said".as_ptr(),
                OWN_WORLD.as_ptr(),
            );
        }
        let said = unsafe { transmute::<Said, Handler>(said) };
        library.connect(
            scripts,
            c"script-message-received::said",
            said,
            self.itself(),
        );
        let html = text(html);
        unsafe { (library.webkit_web_view_load_html)(self.view, html.as_ptr(), ptr::null()) };
    }

    pub(super) fn pass_on(&'static self, message: &str) {
        self.run(&format!("chrome.webview.hear({message})"), None, |_| {});
    }
}
