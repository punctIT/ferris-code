use std::env::consts::ARCH;

use crate::linux::archive::{Item, ar, squeeze, tar};
use crate::linux::files::{DESKTOP_ENTRY, icons};
use crate::linux::needs::{BETTER_WITH, must_have};
use crate::linux::{NAME, TERMINAL_NAME, now, read};
use crate::{Job, MAKER, Product, SITE};

const FORMAT: &str = "2.0\n";
const PROFILE: &str = include_str!("../../linux/apparmor");
const AFTER_INSTALLING: &str = include_str!("../../linux/deb/postinst");
const AFTER_REMOVING: &str = include_str!("../../linux/deb/postrm");

fn machine() -> &'static str {
    match ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => other,
    }
}

pub fn file(product: &Product) -> String {
    format!("{NAME}_{}_{}.deb", product.version, machine())
}

pub fn pack(job: &Job<'_>) -> Result<Vec<u8>, String> {
    let (app, terminal) = (read(job.app)?, read(job.terminal)?);
    let needs = must_have(&[&app, &terminal]);
    let mut items = vec![
        Item::program(format!("./usr/bin/{NAME}"), app),
        Item::program(format!("./usr/bin/{TERMINAL_NAME}"), terminal),
        Item::file(
            format!("./usr/share/applications/{NAME}.desktop"),
            DESKTOP_ENTRY,
        ),
        Item::file(
            format!("./usr/share/doc/{NAME}/copyright"),
            read(&job.project.join("LICENSE"))?,
        ),
        Item::file(format!("./usr/share/{NAME}/apparmor"), PROFILE),
    ];
    items.extend(icons(job, "./usr/share/icons")?);
    let size: usize = items.iter().map(|item| item.bytes.len()).sum();
    let about = [
        Item::file("./control", control(&job.product, &needs, size)),
        Item::program("./postinst", AFTER_INSTALLING),
        Item::program("./postrm", AFTER_REMOVING),
    ];
    let time = now();
    let parts = [
        ("debian-binary", FORMAT.into()),
        ("control.tar.gz", squeeze(&tar::pack(&about, time)?)?),
        ("data.tar.gz", squeeze(&tar::pack(&items, time)?)?),
    ];
    Ok(ar::pack(&parts, time))
}

fn control(product: &Product, needs: &str, size: usize) -> String {
    let version = &product.version;
    let machine = machine();
    let kibibytes = size.div_ceil(1024);
    let better_with = BETTER_WITH.join(", ");
    format!(
        "Package: {NAME}\n\
         Version: {version}\n\
         Architecture: {machine}\n\
         Maintainer: {MAKER}\n\
         Installed-Size: {kibibytes}\n\
         Depends: {needs}\n\
         Recommends: {better_with}\n\
         Section: devel\n\
         Priority: optional\n\
         Homepage: {SITE}\n\
         Description: A coding agent with a window of its own\n \
         Describe what to build, fix or explain. The agent reads the project,\n \
         changes files and runs commands, and asks before it does.\n \
         {TERMINAL_NAME} is the same agent in a terminal.\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_control_file_has_what_dpkg_needs() {
        let control = control(&Product::ferris_code(), "libc6 (>= 2.39)", 2_000);
        for field in [
            "Package: ferris-code\n",
            "Depends: libc6",
            "Installed-Size: 2\n",
        ] {
            assert!(control.contains(field), "{field}");
        }
        let long: Vec<_> = control
            .lines()
            .skip_while(|line| !line.starts_with("Description"))
            .collect();
        assert_eq!(long.len(), 4);
        assert!(long[1..].iter().all(|line| line.starts_with(" ")));
        assert!(control.ends_with(".\n"));
    }
}
