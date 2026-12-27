pub const GIT: &str = "git";

pub const WRITE_FOR_GIT: &[&str] = &[
    "add",
    "am",
    "checkout",
    "cherry-pick",
    "commit",
    "fetch",
    "merge",
    "mv",
    "pull",
    "push",
    "rebase",
    "reset",
    "restore",
    "revert",
    "rm",
    "switch",
];

pub const SHARE_NAMES: &[&str] = &["cargo", "rustc"];

pub const ALWAYS_ONLINE: &[&str] = &[
    "bunx",
    "choco",
    "curl",
    "gh",
    "invoke-restmethod",
    "invoke-webrequest",
    "irm",
    "iwr",
    "npx",
    "pnpx",
    "rsync",
    "scoop",
    "scp",
    "ssh",
    "wget",
    "winget",
];

type Programs = &'static [&'static str];

pub const ONLINE_WITH: &[(Programs, Programs)] = &[
    (
        &["cargo"],
        &["add", "fetch", "install", "publish", "search", "update"],
    ),
    (&[GIT], &["clone", "ls-remote", "submodule"]),
    (&["go"], &["get", "install", "mod"]),
    (
        &["pip", "pip3", "pipx", "poetry", "uv", "uvx"],
        &["add", "download", "install", "lock", "sync", "update"],
    ),
    (
        &["bun", "corepack", "npm", "pnpm", "yarn"],
        &[
            "add", "audit", "ci", "create", "dlx", "exec", "i", "install", "outdated", "publish",
            "update", "upgrade", "view",
        ],
    ),
    (&["dotnet"], &["add", "new", "restore", "tool"]),
    (
        &["bundle", "composer", "gem"],
        &["install", "require", "update"],
    ),
];
