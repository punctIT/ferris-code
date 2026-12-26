use std::cell::{Cell, RefCell};

use x11rb::connection::Connection;
use x11rb::protocol::shape::{ConnectionExt as _, SK, SO};
use x11rb::protocol::xproto::{ClipOrdering, ConnectionExt as _, InputFocus, Rectangle, Window};
use x11rb::resource_manager::new_from_default;
use x11rb::rust_connection::RustConnection;

use crate::platform::web::webkit::helper::library::{Library, Object};
use crate::platform::web::webkit::helper::shape::seen;
use crate::platform::web::{Area, Place};

const PLAIN: f64 = 96.0;

pub struct Pane {
    library: &'static Library,
    wire: RustConnection,
    frame: Object,
    window: Window,
    parent: Window,
    place: RefCell<Place>,
    is_seen: Cell<bool>,
    is_up: Cell<bool>,
}

fn rectangle(area: &Area) -> Rectangle {
    Rectangle {
        x: area.left as i16,
        y: area.top as i16,
        width: (area.right - area.left) as u16,
        height: (area.bottom - area.top) as u16,
    }
}

impl Pane {
    pub fn inside(
        library: &'static Library,
        frame: Object,
        parent: Window,
        place: Place,
    ) -> Result<Self, String> {
        let (wire, _) = x11rb::connect(None).map_err(|err| err.to_string())?;
        let window = unsafe {
            (library.gtk_widget_realize)(frame);
            let window = (library.gtk_widget_get_window)(frame);
            (library.gdk_x11_window_set_frame_sync_enabled)(window, 0);
            (library.gdk_x11_window_get_xid)(window) as Window
        };
        let pane = Self {
            library,
            wire,
            frame,
            window,
            parent,
            place: RefCell::new(place),
            is_seen: Cell::new(false),
            is_up: Cell::new(false),
        };
        pane.move_in().map_err(|err| err.to_string())?;
        pane.stand();
        Ok(pane)
    }

    fn move_in(&self) -> Result<(), Box<dyn std::error::Error>> {
        unsafe { (self.library.gdk_display_sync)((self.library.gdk_display_get_default)()) };
        let moved = self.wire.reparent_window(self.window, self.parent, 0, 0)?;
        Ok(moved.check()?)
    }

    pub fn scale(&self) -> f64 {
        let known = new_from_default(&self.wire).ok();
        let dots = known.and_then(|known| known.get_value::<f64>("Xft.dpi", "").ok().flatten());
        dots.map_or(1.0, |dots| dots / PLAIN).clamp(0.5, 5.0)
    }

    pub fn put(&self, place: Place) {
        self.place.replace(place);
        self.stand();
    }

    pub fn show(&self) {
        self.is_seen.set(true);
        self.stand();
        self.come_up();
    }

    pub fn hide(&self) {
        self.is_seen.set(false);
        self.is_up.set(false);
        unsafe { (self.library.gtk_widget_hide)(self.frame) };
    }

    pub fn come_up(&self) {
        if !self.is_up.replace(true) {
            unsafe { (self.library.gtk_widget_show)(self.frame) };
        }
    }

    pub fn take_focus(&self) {
        self.focus(self.window);
    }

    pub fn give_focus_back(&self) {
        self.focus(self.parent);
    }

    fn focus(&self, window: Window) {
        let to = InputFocus::PARENT;
        let _ = self.wire.set_input_focus(to, window, x11rb::CURRENT_TIME);
        let _ = self.wire.flush();
    }

    fn stand(&self) {
        let place = self.place.borrow();
        let area = place.area;
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        unsafe {
            (self.library.gtk_window_move)(self.frame, area.left, area.top);
            (self.library.gtk_window_resize)(self.frame, width.max(1), height.max(1));
        }
        let parts: Vec<_> = if self.is_seen.get() {
            seen(&place).iter().map(rectangle).collect()
        } else {
            Vec::new()
        };
        let (set, order) = (SO::SET, ClipOrdering::YX_BANDED);
        for kind in [SK::BOUNDING, SK::INPUT] {
            let _ = self
                .wire
                .shape_rectangles(set, kind, order, self.window, 0, 0, &parts);
        }
        let _ = self.wire.flush();
    }
}
