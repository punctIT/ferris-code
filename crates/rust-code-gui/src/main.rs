#![windows_subsystem = "windows"]

mod app;
mod connection;
mod mascot;
mod platform;
mod state;
mod ui;
mod views;

use platform::single_instance::{self, Instance};

fn main() -> eframe::Result {
    match single_instance::claim() {
        Instance::First(listener) => app::launch::run(listener),
        Instance::Second => Ok(()),
    }
}
