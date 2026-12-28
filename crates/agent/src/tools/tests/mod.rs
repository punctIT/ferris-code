mod calls;
mod changing;
mod looking;

use std::sync::Arc;

use common::{SearchEngine, ToolKind, ToolOutput};
use serde_json::{Value, json};

use crate::context::Budget;
use crate::fake::TestFolder;
use crate::project::files::TextFile;
use crate::project::workspace::Boundary;
use crate::provider::Call;
use crate::subagent::Crew;
use crate::tools::*;
use crate::web::{Address, Engine};

struct Project {
    kit: Kit,
    _folder: TestFolder,
    boundary: Boundary,
    held: Arc<()>,
    wanted: Wanted,
    most_bytes: usize,
}

fn project(name: &str) -> Project {
    let folder = TestFolder::new(name);
    folder.write("src/main.rs", "fn main() {\n    println!(\"Salut\");\n}\n");
    folder.write("src/deep/lib.rs", "pub fn Main() {}\n");
    folder.write("target/debug/main.rs", "fn main() {}\n");
    folder.write(".gitignore", "target\n");
    folder.write(".github/ci.yml", "run: main\n");
    folder.write(".git/HEAD", "ref: main\n");
    folder.write(".env", "MAIN_KEY=main\n");
    folder.write("logo.png", "main\0main\n");
    let boundary = Boundary::new(folder.path()).unwrap();
    let (held, wanted) = Wanted::new();
    Project {
        kit: Kit::default(),
        _folder: folder,
        boundary,
        held,
        wanted,
        most_bytes: 4000,
    }
}

impl Project {
    fn change(&self, name: &str, input: Value) -> Result<Report, String> {
        let call = Call {
            id: "1".into(),
            name: name.into(),
            arguments: input.to_string(),
        };
        let Ok(Action::Change(change)) = Action::read(&call) else {
            panic!("{name} changes files");
        };
        let place = self.boundary.locate(change.path()).unwrap();
        let shown = self.boundary.show(&place.path);
        let prepared = change.prepare(&place.path, &shown, &self.kit, self.most_bytes);
        let prepared = prepared.map_err(|refusal| Report::from(refusal).content)?;
        Ok(prepared.apply(1, &self.kit))
    }

    fn text(&self, name: &str) -> String {
        let path = self.boundary.root().join(name);
        TextFile::read(&path).unwrap().unwrap().text
    }

    fn run(&self, name: &str, input: Value) -> Report {
        let call = Call {
            id: "1".into(),
            name: name.into(),
            arguments: input.to_string(),
        };
        let Ok(Action::Look(look)) = Action::read(&call) else {
            panic!("{name} only looks");
        };
        let place = self.boundary.locate(look.path()).unwrap();
        look.run(&Scene {
            boundary: &self.boundary,
            path: &place.path,
            seen: &self.kit.seen,
            album: &self.kit.album,
            most_bytes: self.most_bytes,
            wanted: self.wanted.clone(),
        })
    }
}

fn call(name: &str, arguments: &str) -> Call {
    Call {
        id: "1".into(),
        name: name.into(),
        arguments: arguments.into(),
    }
}
