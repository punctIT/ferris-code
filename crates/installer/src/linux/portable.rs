use std::env::consts::ARCH;

use crate::linux::archive::{Item, squeeze, tar};
use crate::linux::files::{DESKTOP_ENTRY, icons};
use crate::linux::{NAME, TERMINAL_NAME, now, read};
use crate::{Job, Product};

const INSTALL: &str = include_str!("../../linux/portable/install.sh");
const UNINSTALL: &str = include_str!("../../linux/portable/uninstall.sh");

fn folder(product: &Product) -> String {
    let machine = if ARCH == "x86_64" { "x64" } else { ARCH };
    format!("{NAME}-{}-linux-{machine}", product.version)
}

pub fn file(product: &Product) -> String {
    format!("{}.tar.gz", folder(product))
}

pub fn pack(job: &Job<'_>) -> Result<Vec<u8>, String> {
    let folder = folder(&job.product);
    let mut items = vec![
        Item::program(format!("{folder}/{NAME}"), read(job.app)?),
        Item::program(format!("{folder}/{TERMINAL_NAME}"), read(job.terminal)?),
        Item::program(format!("{folder}/install.sh"), INSTALL),
        Item::program(format!("{folder}/uninstall.sh"), UNINSTALL),
        Item::file(format!("{folder}/{NAME}.desktop"), DESKTOP_ENTRY),
        Item::file(
            format!("{folder}/LICENSE"),
            read(&job.project.join("LICENSE"))?,
        ),
    ];
    items.extend(icons(job, &format!("{folder}/icons"))?);
    squeeze(&tar::pack(&items, now())?)
}
