use std::fs::{self, File};
use std::path::Path;

pub const WITHOUT_SHARED_BUFFERS: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";

const CARDS: &str = "/dev/dri";
const DRAWS: &str = "renderD";
const NVIDIA: &str = "/proc/driver/nvidia/version";

pub fn can_share_buffers() -> bool {
    !Path::new(NVIDIA).exists() && has_card_in(Path::new(CARDS))
}

fn has_card_in(folder: &Path) -> bool {
    let Ok(cards) = fs::read_dir(folder) else {
        return false;
    };
    cards
        .flatten()
        .filter(|card| card.file_name().to_string_lossy().starts_with(DRAWS))
        .any(|card| {
            let opened = File::options().read(true).write(true).open(card.path());
            opened.is_ok()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_card_that_draws_counts() {
        let name = format!("ferris-code-cards-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        assert!(!has_card_in(&folder));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("card0"), "").unwrap();
        assert!(!has_card_in(&folder));
        fs::write(folder.join("renderD128"), "").unwrap();
        assert!(has_card_in(&folder));
        fs::remove_dir_all(&folder).unwrap();
    }
}
