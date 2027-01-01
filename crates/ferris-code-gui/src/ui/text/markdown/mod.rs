pub mod inline;

use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::cache::{ComputerMut, FrameCache};

use common::client::markdown::parse_in;

pub use common::client::markdown::is_address;
pub use common::{Alignment, Item, Line, Piece, Table};

#[derive(Default)]
struct Reading;

impl ComputerMut<(&str, &str), Arc<Vec<Piece>>> for Reading {
    fn compute(&mut self, (text, folder): (&str, &str)) -> Arc<Vec<Piece>> {
        Arc::new(parse_in(text, folder))
    }
}

pub fn read(ctx: &Context, text: &str) -> Arc<Vec<Piece>> {
    read_in(ctx, text, "")
}

pub fn read_in(ctx: &Context, text: &str, folder: &str) -> Arc<Vec<Piece>> {
    type Cache = FrameCache<Arc<Vec<Piece>>, Reading>;
    ctx.memory_mut(|m| m.caches.cache::<Cache>().get((text, folder)).clone())
}
