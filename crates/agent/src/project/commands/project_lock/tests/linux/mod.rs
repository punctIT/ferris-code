mod escapes;
mod files;
mod internet;

use crate::project::commands::project_lock::is_possible;

fn can_be_tried() -> bool {
    if !is_possible() {
        eprintln!("commands can't be locked on this computer, so this wasn't tried");
    }
    is_possible()
}
