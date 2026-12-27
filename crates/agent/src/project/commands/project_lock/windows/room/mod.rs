mod desktop;
mod internet;
mod limits;
pub mod names;

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::project::commands::Reach;
use crate::project::commands::process::system::Family;
use crate::project::commands::project_lock::Wish;
use crate::project::commands::project_lock::windows::access::sid::Sid;
use desktop::Desktop;

pub struct Room {
    desktop: &'static Desktop,
    online: AtomicBool,
}

impl Room {
    pub fn new(all_commands: &Sid, online: bool) -> io::Result<Self> {
        names::are_shared();
        Ok(Self {
            desktop: desktop::of_all_commands(all_commands)?,
            online: AtomicBool::new(online),
        })
    }

    pub fn desktop(&self) -> Vec<u16> {
        self.desktop.name.clone()
    }

    pub fn shut(&self, family: &Family) -> io::Result<()> {
        limits::keep_apart(family)?;
        if self.online.load(Ordering::Relaxed) {
            return Ok(());
        }
        limits::keep_offline(family)
    }

    pub fn let_online(&self, family: &Family) -> bool {
        let is_open = limits::let_online(family).is_ok();
        self.online.fetch_or(is_open, Ordering::Relaxed);
        is_open
    }

    pub fn wish(&self, family: &Family) -> Option<Wish> {
        let family = family.job().query_process_id_list().ok()?;
        if let Some(title) = self.desktop.window_of(&family) {
            return Some(Wish {
                needs: Reach::Everything,
                tried: format!("It opened a window: {title}"),
            });
        }
        if self.online.load(Ordering::Relaxed) {
            return None;
        }
        internet::reached_for_by(&family)
    }
}
