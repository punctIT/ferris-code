pub(super) struct Table {
    pub name: &'static str,
    keys: usize,
    columns: &'static [(&'static str, &'static str)],
}

const STEP: &[(&str, &str)] = &[
    ("Action", "CHAR(72) NOT NULL"),
    ("Condition", "CHAR(255)"),
    ("Sequence", "SHORT"),
];

pub(super) const PROPERTY: Table = Table {
    name: "Property",
    keys: 1,
    columns: &[
        ("Property", "CHAR(72) NOT NULL"),
        ("Value", "LONGCHAR NOT NULL LOCALIZABLE"),
    ],
};

pub(super) const DIRECTORY: Table = Table {
    name: "Directory",
    keys: 1,
    columns: &[
        ("Directory", "CHAR(72) NOT NULL"),
        ("Directory_Parent", "CHAR(72)"),
        ("DefaultDir", "CHAR(255) NOT NULL LOCALIZABLE"),
    ],
};

pub(super) const COMPONENT: Table = Table {
    name: "Component",
    keys: 1,
    columns: &[
        ("Component", "CHAR(72) NOT NULL"),
        ("ComponentId", "CHAR(38)"),
        ("Directory_", "CHAR(72) NOT NULL"),
        ("Attributes", "SHORT NOT NULL"),
        ("Condition", "CHAR(255)"),
        ("KeyPath", "CHAR(72)"),
    ],
};

pub(super) const FEATURE: Table = Table {
    name: "Feature",
    keys: 1,
    columns: &[
        ("Feature", "CHAR(38) NOT NULL"),
        ("Feature_Parent", "CHAR(38)"),
        ("Title", "CHAR(64) LOCALIZABLE"),
        ("Description", "CHAR(255) LOCALIZABLE"),
        ("Display", "SHORT"),
        ("Level", "SHORT NOT NULL"),
        ("Directory_", "CHAR(72)"),
        ("Attributes", "SHORT NOT NULL"),
    ],
};

pub(super) const FEATURE_COMPONENTS: Table = Table {
    name: "FeatureComponents",
    keys: 2,
    columns: &[
        ("Feature_", "CHAR(38) NOT NULL"),
        ("Component_", "CHAR(72) NOT NULL"),
    ],
};

pub(super) const FILE: Table = Table {
    name: "File",
    keys: 1,
    columns: &[
        ("File", "CHAR(72) NOT NULL"),
        ("Component_", "CHAR(72) NOT NULL"),
        ("FileName", "CHAR(255) NOT NULL LOCALIZABLE"),
        ("FileSize", "LONG NOT NULL"),
        ("Version", "CHAR(72)"),
        ("Language", "CHAR(20)"),
        ("Attributes", "SHORT"),
        ("Sequence", "SHORT NOT NULL"),
    ],
};

pub(super) const MEDIA: Table = Table {
    name: "Media",
    keys: 1,
    columns: &[
        ("DiskId", "SHORT NOT NULL"),
        ("LastSequence", "SHORT NOT NULL"),
        ("DiskPrompt", "CHAR(64) LOCALIZABLE"),
        ("Cabinet", "CHAR(255)"),
        ("VolumeLabel", "CHAR(32)"),
        ("Source", "CHAR(72)"),
    ],
};

pub(super) const REGISTRY: Table = Table {
    name: "Registry",
    keys: 1,
    columns: &[
        ("Registry", "CHAR(72) NOT NULL"),
        ("Root", "SHORT NOT NULL"),
        ("Key", "CHAR(255) NOT NULL LOCALIZABLE"),
        ("Name", "CHAR(255) LOCALIZABLE"),
        ("Value", "LONGCHAR LOCALIZABLE"),
        ("Component_", "CHAR(72) NOT NULL"),
    ],
};

pub(super) const REMOVE_FILE: Table = Table {
    name: "RemoveFile",
    keys: 1,
    columns: &[
        ("FileKey", "CHAR(72) NOT NULL"),
        ("Component_", "CHAR(72) NOT NULL"),
        ("FileName", "CHAR(255) LOCALIZABLE"),
        ("DirProperty", "CHAR(72) NOT NULL"),
        ("InstallMode", "SHORT NOT NULL"),
    ],
};

pub(super) const SHORTCUT: Table = Table {
    name: "Shortcut",
    keys: 1,
    columns: &[
        ("Shortcut", "CHAR(72) NOT NULL"),
        ("Directory_", "CHAR(72) NOT NULL"),
        ("Name", "CHAR(128) NOT NULL LOCALIZABLE"),
        ("Component_", "CHAR(72) NOT NULL"),
        ("Target", "CHAR(72) NOT NULL"),
        ("Arguments", "CHAR(255)"),
        ("Description", "CHAR(255) LOCALIZABLE"),
        ("Hotkey", "SHORT"),
        ("Icon_", "CHAR(72)"),
        ("IconIndex", "SHORT"),
        ("ShowCmd", "SHORT"),
        ("WkDir", "CHAR(72)"),
    ],
};

pub(super) const ENVIRONMENT: Table = Table {
    name: "Environment",
    keys: 1,
    columns: &[
        ("Environment", "CHAR(72) NOT NULL"),
        ("Name", "CHAR(255) NOT NULL LOCALIZABLE"),
        ("Value", "CHAR(255) LOCALIZABLE"),
        ("Component_", "CHAR(72) NOT NULL"),
    ],
};

pub(super) const ICON: Table = Table {
    name: "Icon",
    keys: 1,
    columns: &[("Name", "CHAR(72) NOT NULL"), ("Data", "OBJECT NOT NULL")],
};

pub(super) const UPGRADE: Table = Table {
    name: "Upgrade",
    keys: 5,
    columns: &[
        ("UpgradeCode", "CHAR(38) NOT NULL"),
        ("VersionMin", "CHAR(20)"),
        ("VersionMax", "CHAR(20)"),
        ("Language", "CHAR(255)"),
        ("Attributes", "LONG NOT NULL"),
        ("Remove", "CHAR(255)"),
        ("ActionProperty", "CHAR(72) NOT NULL"),
    ],
};

pub(super) const LAUNCH_CONDITION: Table = Table {
    name: "LaunchCondition",
    keys: 1,
    columns: &[
        ("Condition", "CHAR(255) NOT NULL"),
        ("Description", "CHAR(255) NOT NULL LOCALIZABLE"),
    ],
};

pub(super) const CUSTOM_ACTION: Table = Table {
    name: "CustomAction",
    keys: 1,
    columns: &[
        ("Action", "CHAR(72) NOT NULL"),
        ("Type", "SHORT NOT NULL"),
        ("Source", "CHAR(72)"),
        ("Target", "CHAR(255)"),
    ],
};

pub(super) const fn steps(name: &'static str) -> Table {
    Table {
        name,
        keys: 1,
        columns: STEP,
    }
}

impl Table {
    pub(super) fn create(&self) -> String {
        let columns = self.columns.iter();
        let columns = columns.map(|(name, kind)| format!("`{name}` {kind}"));
        let columns = columns.collect::<Vec<_>>().join(", ");
        let keys = names(&self.columns[..self.keys]);
        format!(
            "CREATE TABLE `{}` ({columns} PRIMARY KEY {keys})",
            self.name
        )
    }

    pub(super) fn insert(&self) -> String {
        let cells = vec!["?"; self.columns.len()].join(", ");
        let columns = names(self.columns);
        format!("INSERT INTO `{}` ({columns}) VALUES ({cells})", self.name)
    }
}

fn names(columns: &[(&str, &str)]) -> String {
    let names = columns.iter().map(|(name, _)| format!("`{name}`"));
    names.collect::<Vec<_>>().join(", ")
}
