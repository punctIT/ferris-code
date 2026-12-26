use crate::Job;
use crate::linux::archive::Item;
use crate::linux::{NAME, read};

pub const DESKTOP_ENTRY: &str = include_str!("../../linux/ferris-code.desktop");
const ICONS: [(&str, &str); 3] = [
    ("scalable", "icon.svg"),
    ("256x256", "icon.png"),
    ("128x128", "icon-small.png"),
];

pub fn icons(job: &Job<'_>, folder: &str) -> Result<Vec<Item>, String> {
    let from = job.project.join("assets/icon");
    let icon = |(size, file): &(&str, &str)| {
        let ending = file.rsplit('.').next().unwrap_or_default();
        let to = format!("{folder}/hicolor/{size}/apps/{NAME}.{ending}");
        Ok(Item::file(to, read(&from.join(file))?))
    };
    ICONS.iter().map(icon).collect()
}
