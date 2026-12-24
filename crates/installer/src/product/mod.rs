#[allow(unsafe_code)]
pub mod payload;
pub(super) mod wide_text;

use std::fmt;

pub const EXE: &str = "ferris-code.exe";
pub const MAKER: &str = "punctIT";
pub const SITE: &str = "https://github.com/punctIT/ferris-code";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub name: String,
    pub version: Version,
    pub upgrade_code: String,
}

impl Product {
    pub fn ferris_code() -> Self {
        Self {
            name: "ferris-code".into(),
            version: Version::read(env!("CARGO_PKG_VERSION")).expect("a version like 1.2.3"),
            upgrade_code: "{6E0B7C0D-3C57-4C0E-9B0A-7A4F5D1E8C26}".into(),
        }
    }

    pub fn package_file(&self) -> String {
        format!("{}-{}-x64.msi", self.name, self.version)
    }

    pub fn setup_file(&self) -> String {
        format!("{}-{}-setup.exe", self.name, self.version)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u16; 3]);

impl Version {
    pub fn read(text: &str) -> Option<Self> {
        let numbers = text.split(['-', '+']).next()?;
        let mut parts = numbers.split('.').map(str::parse);
        let mut next = || parts.next()?.ok();
        Some(Self([next()?, next()?, next()?]))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.0;
        write!(f, "{major}.{minor}.{patch}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_read_and_compared() {
        let read = |text| Version::read(text).unwrap();
        assert!(read("0.10.0") > read("0.9.3"));
        assert_eq!(read("1.2.3-beta.1"), read("1.2.3"));
        assert_eq!(read("1.2.3").to_string(), "1.2.3");
        assert_eq!(Version::read("1.2"), None);
        assert_eq!(Version::read("one"), None);
    }
}
