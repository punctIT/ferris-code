const MARK: &[u8] = b"GLIBC_2.";
const OLDEST: u32 = 17;

const ALWAYS: [&str; 10] = [
    "libgcc-s1",
    "libssl3t64 | libssl3",
    "libx11-6",
    "libx11-xcb1",
    "libxcursor1",
    "libxi6",
    "libxkbcommon0",
    "libxkbcommon-x11-0",
    "libegl1 | libvulkan1",
    "xdg-utils",
];

pub const BETTER_WITH: [&str; 8] = [
    "fonts-ubuntu | fonts-open-sans | fonts-noto-core | fonts-dejavu-core",
    "gnome-keyring | kwalletmanager | keepassxc",
    "libgl1-mesa-dri",
    "libpoppler-glib8t64 | libpoppler-glib8",
    "libwayland-client0",
    "libwebkit2gtk-4.1-0",
    "mesa-vulkan-drivers | libvulkan1",
    "xdg-desktop-portal",
];

fn newest_glibc(app: &[u8]) -> u32 {
    let found = app.windows(MARK.len()).enumerate();
    let versions = found
        .filter(|(_, part)| *part == MARK)
        .filter_map(|(at, _)| {
            let digits = app[at + MARK.len()..].iter().take(3);
            let digits: Vec<u8> = digits.copied().take_while(u8::is_ascii_digit).collect();
            String::from_utf8(digits).ok()?.parse().ok()
        });
    versions.max().unwrap_or(OLDEST).max(OLDEST)
}

pub fn must_have(programs: &[&[u8]]) -> String {
    let newest = programs.iter().map(|program| newest_glibc(program)).max();
    let glibc = format!("libc6 (>= 2.{})", newest.unwrap_or(OLDEST));
    let rest = ALWAYS.iter().map(ToString::to_string);
    let all: Vec<_> = std::iter::once(glibc).chain(rest).collect();
    all.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_glibc_is_found_in_the_program() {
        let app = b"\0GLIBC_2.2.5\0GLIBC_2.39\0GLIBC_2.4\0GLIBC_PRIVATE\0";
        assert_eq!(newest_glibc(app), 39);
        assert_eq!(newest_glibc(b"nothing"), OLDEST);
        let all = must_have(&[b"nothing", app]);
        assert!(all.starts_with("libc6 (>= 2.39), libgcc-s1"), "{all}");
    }
}
