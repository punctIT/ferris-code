mod cabinet;
mod codes;
#[allow(unsafe_code)]
pub(crate) mod database;
mod tables;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use crate::windows::EXE;
use crate::windows::package::database::{Cell, Database};
use crate::windows::package::tables::{Table, steps};
use crate::{MAKER, Product, SITE, Version};

const FOLDER: &str = "INSTALLDIR";
const MENU: &str = "ProgramMenuFolder";
const PART: &str = "App";
const PART_KEY: &str = "Folder";
const PART_IN_REGISTRY_64_BIT: i32 = 4 + 256;
const CURRENT_USER: i32 = 1;
const ON_UNINSTALL: i32 = 2;
const COMPRESSED_FOR_ONE_USER: i32 = 2 + 8;
const WINDOWS_INSTALLER_5: i32 = 500;
const SET_PROPERTY: i32 = 51;
const FROM_AND_TO_INCLUDED: i32 = 256 + 512;
const ONLY_LOOK: i32 = 2;
const APP_ICON: &str = "app.ico";

const COSTS: [(&str, i32); 3] = [
    ("CostInitialize", 800),
    ("FileCost", 900),
    ("CostFinalize", 1000),
];
const INSTALL: [(&str, i32); 18] = [
    ("FindRelatedProducts", 25),
    ("LaunchConditions", 100),
    ("InstallValidate", 1400),
    ("InstallInitialize", 1500),
    ("RemoveExistingProducts", 1510),
    ("ProcessComponents", 1600),
    ("UnpublishFeatures", 1800),
    ("RemoveRegistryValues", 2600),
    ("RemoveShortcuts", 3200),
    ("RemoveFiles", 3500),
    ("InstallFiles", 4000),
    ("CreateShortcuts", 4500),
    ("WriteRegistryValues", 5000),
    ("RegisterUser", 6000),
    ("RegisterProduct", 6100),
    ("PublishFeatures", 6300),
    ("PublishProduct", 6400),
    ("InstallFinalize", 6600),
];
const COPY_OUT: [(&str, i32); 5] = [
    ("InstallValidate", 1400),
    ("InstallInitialize", 1500),
    ("InstallAdminPackage", 3900),
    ("InstallFiles", 4000),
    ("InstallFinalize", 6600),
];

pub struct Contents<'a> {
    pub app: &'a Path,
    pub license: &'a Path,
    pub icon: &'a Path,
}

pub fn make(
    product: &Product,
    contents: &Contents<'_>,
    work: &Path,
    to: &Path,
) -> Result<(), String> {
    let cabinet = cabinet::pack(
        &[("app", contents.app), ("license", contents.license)],
        work,
    )?;
    if to.exists() {
        fs::remove_file(to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    let database = Database::create(to)?;
    about(&database, product)?;
    parts(&database, product)?;
    files(&database, product, contents)?;
    upgrades(&database, product)?;
    order(&database)?;
    let stream = "INSERT INTO `_Streams` (`Name`, `Data`) VALUES (?, ?)";
    database.run(stream, &["app.cab".into(), Cell::File(cabinet)])?;
    database.save()
}

pub fn read(package: &Path) -> Result<Product, String> {
    let database = Database::open(package)?;
    let property = |name: &str| {
        let query = format!("SELECT `Value` FROM `Property` WHERE `Property` = '{name}'");
        database.first(&query)?.ok_or(format!("no {name}"))
    };
    Ok(Product {
        name: property("ProductName")?,
        version: Version::read(&property("ProductVersion")?).ok_or("no version")?,
        upgrade_code: property("UpgradeCode")?,
    })
}

fn about(database: &Database, product: &Product) -> Result<(), String> {
    let version = product.version.to_string();
    let property = |name: &str, value: &str| vec![name.into(), value.into()];
    let rows = vec![
        property("ProductCode", &codes::new_code()?),
        property("ProductLanguage", "1033"),
        property("ProductName", &product.name),
        property("ProductVersion", &version),
        property("Manufacturer", MAKER),
        property("UpgradeCode", &product.upgrade_code),
        property("ARPPRODUCTICON", APP_ICON),
        property("ARPURLINFOABOUT", SITE),
        property("ARPNOMODIFY", "1"),
        property("ARPNOREPAIR", "1"),
        property("REINSTALLMODE", "amus"),
        property("SecureCustomProperties", "OLDER;NEWER"),
    ];
    fill(database, &tables::PROPERTY, rows)?;
    database.describe(&[
        (2, "Installation Database".into()),
        (3, product.name.as_str().into()),
        (4, MAKER.into()),
        (5, "Installer".into()),
        (6, format!("Installs {} {version}", product.name).into()),
        (7, "x64;1033".into()),
        (9, codes::new_code()?.into()),
        (14, WINDOWS_INSTALLER_5.into()),
        (15, COMPRESSED_FOR_ONE_USER.into()),
        (18, MAKER.into()),
        (19, 2.into()),
    ])
}

fn parts(database: &Database, product: &Product) -> Result<(), String> {
    let name = &product.name;
    let folder = |id: &str, parent: Cell, name: &str| vec![id.into(), parent, name.into()];
    let folders = vec![
        folder("TARGETDIR", Cell::Empty, "SourceDir"),
        folder("LocalAppDataFolder", "TARGETDIR".into(), "."),
        folder("Programs", "LocalAppDataFolder".into(), "Programs"),
        folder(FOLDER, "Programs".into(), &both_names(name, "")),
        folder(MENU, "TARGETDIR".into(), "."),
    ];
    fill(database, &tables::DIRECTORY, folders)?;
    let part = vec![
        PART.into(),
        codes::lasting_code(&product.upgrade_code, PART).into(),
        FOLDER.into(),
        PART_IN_REGISTRY_64_BIT.into(),
        Cell::Empty,
        PART_KEY.into(),
    ];
    fill(database, &tables::COMPONENT, vec![part])?;
    let feature = vec![
        PART.into(),
        Cell::Empty,
        name.as_str().into(),
        Cell::Empty,
        1.into(),
        1.into(),
        FOLDER.into(),
        0.into(),
    ];
    fill(database, &tables::FEATURE, vec![feature])?;
    let belongs = vec![PART.into(), PART.into()];
    fill(database, &tables::FEATURE_COMPONENTS, vec![belongs])?;
    let key = vec![
        PART_KEY.into(),
        CURRENT_USER.into(),
        format!("Software\\{name}").into(),
        "Folder".into(),
        format!("[{FOLDER}]").into(),
        PART.into(),
    ];
    fill(database, &tables::REGISTRY, vec![key])
}

fn files(database: &Database, product: &Product, contents: &Contents<'_>) -> Result<(), String> {
    let size = |path: &Path| -> Result<i32, String> {
        let about = fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        i32::try_from(about.len()).map_err(|e| e.to_string())
    };
    let app = vec![
        "app".into(),
        PART.into(),
        both_names(EXE.trim_end_matches(".exe"), ".exe").into(),
        size(contents.app)?.into(),
        format!("{}.0", product.version).into(),
        "1033".into(),
        Cell::Empty,
        1.into(),
    ];
    let license = vec![
        "license".into(),
        PART.into(),
        "LICENSE.txt".into(),
        size(contents.license)?.into(),
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        2.into(),
    ];
    fill(database, &tables::FILE, vec![app, license])?;
    let disk = vec![
        1.into(),
        2.into(),
        Cell::Empty,
        "#app.cab".into(),
        Cell::Empty,
        Cell::Empty,
    ];
    fill(database, &tables::MEDIA, vec![disk])?;
    let icon = vec![APP_ICON.into(), Cell::File(contents.icon.to_owned())];
    fill(database, &tables::ICON, vec![icon])?;
    let shortcut = vec![
        "Menu".into(),
        MENU.into(),
        both_names(&product.name, "").into(),
        PART.into(),
        "[#app]".into(),
        Cell::Empty,
        "A coding agent for the desktop".into(),
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        FOLDER.into(),
    ];
    fill(database, &tables::SHORTCUT, vec![shortcut])?;
    let empty_folder = vec![
        "Folder".into(),
        PART.into(),
        Cell::Empty,
        FOLDER.into(),
        ON_UNINSTALL.into(),
    ];
    fill(database, &tables::REMOVE_FILE, vec![empty_folder])
}

fn upgrades(database: &Database, product: &Product) -> Result<(), String> {
    let version = || product.version.to_string().into();
    let code = || product.upgrade_code.as_str().into();
    let older = vec![
        code(),
        "0.0.0".into(),
        version(),
        Cell::Empty,
        FROM_AND_TO_INCLUDED.into(),
        Cell::Empty,
        "OLDER".into(),
    ];
    let newer = vec![
        code(),
        version(),
        Cell::Empty,
        Cell::Empty,
        ONLY_LOOK.into(),
        Cell::Empty,
        "NEWER".into(),
    ];
    fill(database, &tables::UPGRADE, vec![older, newer])?;
    let condition = vec![
        "Installed OR NOT NEWER".into(),
        "A newer version of [ProductName] is already installed.".into(),
    ];
    fill(database, &tables::LAUNCH_CONDITION, vec![condition])?;
    let where_it_is = vec![
        "SayWhere".into(),
        SET_PROPERTY.into(),
        "ARPINSTALLLOCATION".into(),
        format!("[{FOLDER}]").into(),
    ];
    fill(database, &tables::CUSTOM_ACTION, vec![where_it_is])
}

fn order(database: &Database) -> Result<(), String> {
    let step = |(name, place): (&str, i32)| vec![name.into(), Cell::Empty, place.into()];
    let all = |more: &[(&'static str, i32)]| -> Vec<Vec<Cell>> {
        COSTS.iter().chain(more).copied().map(step).collect()
    };
    let mut install = all(&INSTALL);
    install.push(vec!["SayWhere".into(), "NOT Installed".into(), 1010.into()]);
    fill(database, &steps("InstallExecuteSequence"), install)?;
    let start = [
        ("FindRelatedProducts", 25),
        ("LaunchConditions", 100),
        ("ExecuteAction", 1300),
    ];
    fill(database, &steps("InstallUISequence"), all(&start))?;
    fill(database, &steps("AdminExecuteSequence"), all(&COPY_OUT))?;
    let copy = [("ExecuteAction", 1300)];
    fill(database, &steps("AdminUISequence"), all(&copy))
}

fn fill(database: &Database, table: &Table, rows: Vec<Vec<Cell>>) -> Result<(), String> {
    database.run(&table.create(), &[])?;
    let insert = table.insert();
    rows.iter().try_for_each(|row| database.run(&insert, row))
}

fn both_names(name: &str, end: &str) -> String {
    let letters = name.chars().filter(char::is_ascii_alphanumeric);
    let short: String = letters.take(6).collect();
    let short = format!("{short}~1{end}").to_uppercase();
    format!("{short}|{name}{end}")
}
