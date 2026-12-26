use std::path::PathBuf;
use std::ptr;

use crate::platform::web::News;
use crate::platform::web::scripts::{OUTLINE, Outline};
use crate::platform::web::webkit::helper::library::{Library, text};
use crate::platform::web::webkit::helper::page::{OWN_WORLD, Page};

const WHAT_IS_SEEN: i32 = 0;

impl Page {
    pub(super) fn tell_glimpse(&self) {
        if let Some(seen) = self.glimpse.take() {
            self.tell(News::Seen(Some(seen)));
        }
    }

    pub(super) fn look(&'static self, most_bytes: u32, picture: Option<PathBuf>) {
        let (address, title) = (self.address(), self.title());
        let script = format!("{OUTLINE}({most_bytes})");
        self.run(&script, Some(OWN_WORLD), move |written| {
            let outline = written.and_then(|written| serde_json::from_str(&written).ok());
            let is_same = self.address() == address;
            let Some(outline) = outline.filter(|_: &Outline| is_same) else {
                return self.tell(News::Seen(None));
            };
            self.glimpse.replace(Some(outline.of(address, title)));
            match picture {
                Some(picture) => self.draw(picture),
                None => self.tell_glimpse(),
            }
        });
    }

    fn draw(&'static self, picture: PathBuf) {
        let library = self.library;
        let address = self.address();
        let (ready, then) = Library::once(move |view, outcome| {
            let file = text(&picture.display().to_string());
            let is_drawn = unsafe {
                let none = ptr::null_mut();
                let drawn = (library.webkit_web_view_get_snapshot_finish)(view, outcome, none);
                !drawn.is_null() && {
                    let kept = (library.cairo_surface_write_to_png)(drawn, file.as_ptr());
                    (library.cairo_surface_destroy)(drawn);
                    kept == 0
                }
            };
            if is_drawn
                && self.address() == address
                && let Some(seen) = self.glimpse.borrow_mut().as_mut()
            {
                seen.picture = Some(picture.display().to_string());
            }
            self.tell_glimpse();
        });
        let none = ptr::null_mut();
        unsafe {
            (library.webkit_web_view_get_snapshot)(self.view, WHAT_IS_SEEN, 0, none, ready, then);
        }
    }
}
