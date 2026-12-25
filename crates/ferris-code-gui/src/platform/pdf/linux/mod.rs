mod library;

use std::{ptr, slice};

use eframe::egui::{Color32, ColorImage, Vec2, vec2};

use crate::platform::pdf::Trouble;
use crate::platform::pdf::linux::library::{Library, Object, library};

const LOCKED: i32 = 1;
const WITHOUT_ALPHA: i32 = 1;
const POINT: f64 = 96.0 / 72.0;
const LONGEST_SIDE: f64 = 32_000.0;

pub struct Paper {
    library: &'static Library,
    document: Object,
}

unsafe impl Send for Paper {}

impl Drop for Paper {
    fn drop(&mut self) {
        unsafe { (self.library.g_object_unref)(self.document) };
    }
}

impl Paper {
    pub fn open(bytes: &[u8]) -> Result<Self, Trouble> {
        let library = library().ok_or(Trouble::NoEngine)?;
        let mut failure = ptr::null_mut();
        let document = unsafe {
            let bytes = (library.g_bytes_new)(bytes.as_ptr(), bytes.len());
            let open = library.poppler_document_new_from_bytes;
            let document = open(bytes, ptr::null(), &raw mut failure);
            (library.g_bytes_unref)(bytes);
            document
        };
        if !document.is_null() {
            return Ok(Self { library, document });
        }
        let is_locked = unsafe { failure.as_ref() }.is_some_and(|failure| failure.code == LOCKED);
        if !failure.is_null() {
            unsafe { (library.g_error_free)(failure) };
        }
        Err(if is_locked {
            Trouble::HasPassword
        } else {
            Trouble::CantRead
        })
    }

    pub fn sizes(&self) -> Vec<Vec2> {
        let count = unsafe { (self.library.poppler_document_get_n_pages)(self.document) };
        let size = |page| {
            let size = self.with_page(page, |page| Some(self.size(page)));
            size.map_or(Vec2::ZERO, |(width, height)| {
                vec2((width * POINT) as f32, (height * POINT) as f32)
            })
        };
        (0..count).map(size).collect()
    }

    pub fn draw(&self, page: usize, width: u32) -> Option<ColorImage> {
        let page = i32::try_from(page).ok()?;
        self.with_page(page, |page| self.draw_page(page, f64::from(width)))
    }

    fn with_page<T>(&self, page: i32, then: impl FnOnce(Object) -> Option<T>) -> Option<T> {
        let count = unsafe { (self.library.poppler_document_get_n_pages)(self.document) };
        if !(0..count).contains(&page) {
            return None;
        }
        let page = unsafe { (self.library.poppler_document_get_page)(self.document, page) };
        if page.is_null() {
            return None;
        }
        let made = then(page);
        unsafe { (self.library.g_object_unref)(page) };
        made
    }

    fn size(&self, page: Object) -> (f64, f64) {
        let (mut width, mut height) = (0.0, 0.0);
        unsafe {
            (self.library.poppler_page_get_size)(page, &raw mut width, &raw mut height);
        }
        (width, height)
    }

    fn draw_page(&self, page: Object, width: f64) -> Option<ColorImage> {
        let (own_width, own_height) = self.size(page);
        let scale = width / own_width;
        let height = (own_height * scale).round();
        let is_drawable = |side: f64| (1.0..=LONGEST_SIDE).contains(&side);
        if !is_drawable(width) || !is_drawable(height) {
            return None;
        }
        let library = self.library;
        let (across, down) = (width as usize, height as usize);
        unsafe {
            let sheet =
                (library.cairo_image_surface_create)(WITHOUT_ALPHA, across as i32, down as i32);
            let pen = (library.cairo_create)(sheet);
            (library.cairo_set_source_rgb)(pen, 1.0, 1.0, 1.0);
            (library.cairo_paint)(pen);
            (library.cairo_scale)(pen, scale, scale);
            (library.poppler_page_render)(page, pen);
            (library.cairo_destroy)(pen);
            (library.cairo_surface_flush)(sheet);
            let dots = (library.cairo_image_surface_get_data)(sheet);
            let line = (library.cairo_image_surface_get_stride)(sheet) as usize;
            let drawn = (!dots.is_null())
                .then(|| picture(slice::from_raw_parts(dots, line * down), line, across));
            (library.cairo_surface_destroy)(sheet);
            drawn
        }
    }
}

fn picture(dots: &[u8], line: usize, across: usize) -> ColorImage {
    let color = |dot: &[u8; 4]| {
        let [_, red, green, blue] = u32::from_ne_bytes(*dot).to_be_bytes();
        Color32::from_rgb(red, green, blue)
    };
    let lines = dots.chunks_exact(line);
    let size = [across, lines.len()];
    let dots = lines.flat_map(|line| line.as_chunks().0[..across].iter().map(color));
    ColorImage::new(size, dots.collect())
}
