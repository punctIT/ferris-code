mod animation;
pub mod desktop_pet;
mod model;
mod motion;
mod render;
mod widget;

pub use animation::acts::CELEBRATION;
pub use animation::performance::actor::Cue;
pub use motion::pathfinding::route;
pub use render::install;
pub use widget::state::MascotState;
pub use widget::{Mascot, draw, reduce_motion, set_reduce_motion, stage_rect};
