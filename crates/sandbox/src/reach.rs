pub const SIGNS_OF_NO_INTERNET: [&str; 12] = [
    "could not resolve",
    "couldn't resolve",
    "could not be resolved",
    "dns error",
    "eai_again",
    "enetunreach",
    "enotfound",
    "failed to lookup address",
    "getaddrinfo",
    "name or service not known",
    "name resolution",
    "network is unreachable",
];

pub const LIMITS: &str = "[This ran in a sandbox: no internet, no writing outside the project or in .git, .vscode and the like, and the user's other files hidden. If that is why it failed, the command is fine: run the same one again with needs.]";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    Project,
    Online,
    Everything,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wish {
    pub needs: Reach,
    pub tried: String,
}
