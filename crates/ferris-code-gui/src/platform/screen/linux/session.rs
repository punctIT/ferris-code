use std::env;
use std::sync::OnceLock;

use x11rb::NONE;
use x11rb::atom_manager;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt as _, Window};
use x11rb::rust_connection::RustConnection;

const MOST_NUMBERS: u32 = 4096;

atom_manager! {
    pub Atoms: AtomsCookie {
        UTF8_STRING,
        _NET_CLIENT_LIST_STACKING,
        _NET_CURRENT_DESKTOP,
        _NET_WM_CM_S0,
        _NET_WM_DESKTOP,
        _NET_WM_NAME,
        _NET_WM_OPAQUE_REGION,
        _NET_WM_PID,
        _NET_WM_STATE,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_WINDOW_OPACITY,
        _NET_WORKAREA,
    }
}

pub struct Session {
    pub wire: RustConnection,
    pub root: Window,
    pub atoms: Atoms,
}

pub fn session() -> Option<&'static Session> {
    static SESSION: OnceLock<Option<Session>> = OnceLock::new();
    SESSION.get_or_init(Session::open).as_ref()
}

pub fn is_inside_wayland() -> bool {
    env::var_os("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
}

impl Session {
    fn open() -> Option<Self> {
        let (wire, screen) = x11rb::connect(None).ok()?;
        let root = wire.setup().roots.get(screen)?.root;
        let atoms = Atoms::new(&wire).ok()?.reply().ok()?;
        Some(Self { wire, root, atoms })
    }

    pub fn is_see_through(&self) -> bool {
        let asked = self.wire.get_selection_owner(self.atoms._NET_WM_CM_S0);
        let owner = asked.ok().and_then(|asked| asked.reply().ok());
        owner.is_some_and(|owner| owner.owner != NONE)
    }

    pub fn numbers(&self, window: Window, name: Atom) -> Vec<u32> {
        let kind = AtomEnum::ANY;
        let asked = self
            .wire
            .get_property(false, window, name, kind, 0, MOST_NUMBERS);
        let known = asked.ok().and_then(|asked| asked.reply().ok());
        let numbers = known.and_then(|known| Some(known.value32()?.collect()));
        numbers.unwrap_or_default()
    }

    pub fn number(&self, window: Window, name: Atom) -> Option<u32> {
        self.numbers(window, name).first().copied()
    }

    fn title(&self, window: Window) -> Option<Vec<u8>> {
        let (name, kind) = (self.atoms._NET_WM_NAME, self.atoms.UTF8_STRING);
        let asked = self
            .wire
            .get_property(false, window, name, kind, 0, MOST_NUMBERS);
        Some(asked.ok()?.reply().ok()?.value)
    }

    pub fn is_ours(&self, window: Window, title: &str) -> bool {
        self.number(window, self.atoms._NET_WM_PID) == Some(std::process::id())
            && self
                .title(window)
                .is_some_and(|name| name == title.as_bytes())
    }

    pub fn stacked_windows(&self) -> Vec<Window> {
        let asked = self.wire.query_tree(self.root);
        let tree = asked.ok().and_then(|asked| asked.reply().ok());
        tree.map(|tree| tree.children).unwrap_or_default()
    }
}
