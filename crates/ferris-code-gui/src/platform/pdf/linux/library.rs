use std::ffi::{c_char, c_int, c_void};
use std::sync::OnceLock;

use libloading::Library as Loaded;

const NAME: &str = "libpoppler-glib.so.8";

pub type Object = *mut c_void;

#[repr(C)]
pub struct Failure {
    pub kind: u32,
    pub code: c_int,
    pub message: *mut c_char,
}

macro_rules! functions {
    ($($name:ident($($given:ty),*) $(-> $out:ty)?;)*) => {
        pub struct Library {
            $(pub $name: unsafe extern "C" fn($($given),*) $(-> $out)?,)*
        }

        impl Library {
            fn load() -> Result<Self, libloading::Error> {
                let loaded = Box::leak(Box::new(unsafe { Loaded::new(NAME) }?));
                Ok(Self {
                    $($name: *unsafe { loaded.get(stringify!($name).as_bytes()) }?,)*
                })
            }
        }
    };
}

functions! {
    cairo_create(Object) -> Object;
    cairo_destroy(Object);
    cairo_image_surface_create(c_int, c_int, c_int) -> Object;
    cairo_image_surface_get_data(Object) -> *const u8;
    cairo_image_surface_get_stride(Object) -> c_int;
    cairo_paint(Object);
    cairo_scale(Object, f64, f64);
    cairo_set_source_rgb(Object, f64, f64, f64);
    cairo_surface_destroy(Object);
    cairo_surface_flush(Object);
    g_bytes_new(*const u8, usize) -> Object;
    g_bytes_unref(Object);
    g_error_free(*mut Failure);
    g_object_unref(Object);
    poppler_document_get_n_pages(Object) -> c_int;
    poppler_document_get_page(Object, c_int) -> Object;
    poppler_document_new_from_bytes(Object, *const c_char, *mut *mut Failure) -> Object;
    poppler_page_get_size(Object, *mut f64, *mut f64);
    poppler_page_render(Object, Object);
}

pub fn library() -> Option<&'static Library> {
    static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
    let load = || {
        let loaded = Library::load();
        if let Err(err) = &loaded {
            eprintln!("ferris-code: PDFs can't be drawn: {err}");
        }
        loaded.ok()
    };
    LIBRARY.get_or_init(load).as_ref()
}
