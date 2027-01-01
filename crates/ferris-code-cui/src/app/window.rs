use std::ops::DerefMut;
use std::time::Duration;

use appcui::prelude::*;

use crate::app::bars::{Bar, Pressed, keys, place_of, pressed};
use crate::app::edge::{Edge, edge};
use crate::app::link::{Bell, News, Reply, listen};
use crate::app::motion::pace;
use crate::app::rooms::Rooms;
use crate::desk::{Desk, Panel, Shared};
use crate::dialogs;
use crate::ferris::{HEIGHT, Nest, nest};
use crate::look::{Light, colors, theme};
use crate::panels::{Sheet, details, sessions, sheet};
use crate::platform::{bell, terminal};
use crate::stage::{Scene, scene};

const BARS: u32 = 2;

#[MainWindow(
    events = WindowEvents + CommandBarEvents + MenuEvents + AppBarEvents + TimerEvents + BackgroundTaskEvents<News, Reply>,
    custom_events = SceneEvents + SheetEvents + EdgeEvents + NestEvents,
    commands = New + Sessions + Chat + Code + Swap + Folder + Model + Effort + Thinking + Mode + Rename + Pin + Btw + Team + Copy + Compact + Changes + Delete + Agents + Skills + Mcp + Providers + Usage + Theme + Motion + Help + Quit + Left + Right + Thoughts
)]
pub struct Main {
    desk: Shared,
    bell: Option<Bell>,
    is_linked: bool,
    scene: Handle<Scene>,
    list: Handle<Sheet>,
    about: Handle<Sheet>,
    nest: Handle<Nest>,
    edges: [Handle<Edge>; 2],
    bar: Option<Bar>,
    light: Light,
    pace: Option<Duration>,
    arranged: Option<(Rooms, i32)>,
}

impl Main {
    pub fn new(desk: Shared, bell: Option<Bell>) -> Self {
        let place = || layout!("x:0,y:0,w:1,h:1");
        let scene = Scene::new(desk.clone(), place());
        let list = Sheet::beside(desk.clone(), place(), Box::new(sessions::rows));
        let about = Sheet::beside(desk.clone(), place(), Box::new(details::rows));
        let nest = Nest::new(desk.clone(), place());
        let edges = [Panel::Sessions, Panel::Details].map(|panel| Edge::new(desk.clone(), panel));
        let light = desk.read().saved.light;
        let mut main = Self {
            base: MainWindow::new(),
            desk,
            bell,
            is_linked: false,
            scene: Handle::None,
            list: Handle::None,
            about: Handle::None,
            nest: Handle::None,
            edges: [Handle::None; 2],
            bar: None,
            light,
            pace: None,
            arranged: None,
        };
        main.about = main.add(about);
        main.list = main.add(list);
        main.nest = main.add(nest);
        main.edges = edges.map(|edge| main.add(edge));
        main.scene = main.add(scene);
        main.bar = Some(Bar::new(main.appbar()));
        main
    }

    fn follow(&mut self) {
        if self.desk.read().dialogs == 0 {
            does(&self.desk);
        } else {
            does_quietly(&self.desk);
        }
        if self.desk.read().leaves {
            App::close();
            return;
        }
        let scene = self.scene;
        if let Some(scene) = self.control_mut(scene) {
            scene.follow();
        }
        if std::mem::take(&mut self.desk.write().rings) {
            bell::ring();
        }
        self.arrange();
        self.name_the_place();
        let light = self.desk.read().saved.light;
        if light != self.light {
            self.light = light;
            App::set_theme(theme(colors()));
        }
        self.keep_time();
        self.request_update();
    }

    fn name_the_place(&mut self) {
        let place = place_of(&self.desk.read(), self.size().width as usize);
        if let Some(bar) = self.bar.take() {
            bar.write(self.appbar(), &place);
            self.bar = Some(bar);
        }
    }

    fn arrange(&mut self) {
        let size = self.size();
        let (whole, height) = (size.width as i32, size.height as i32);
        let arranged @ (rooms, nest) = {
            let mut desk = self.desk.write();
            let rooms = Rooms::of(&desk, whole);
            let is_at_work = desk.talk().is_some_and(|talk| talk.is_busy());
            let nest = match is_at_work {
                true => 0,
                false => room_for_ferris(&desk, rooms.right, height),
            };
            desk.shows_ferris = nest > 0 || is_at_work || desk.shown.is_none();
            (rooms, nest)
        };
        if self.arranged.replace(arranged) == Some(arranged) {
            return;
        }
        {
            let mut desk = self.desk.write();
            (desk.shows_sessions, desk.shows_details) = (rooms.left > 0, rooms.right > 0);
            (desk.room, desk.wide) = (size.height.saturating_sub(4), size.width);
        }
        let (start, width) = rooms.middle();
        let right = whole - rooms.right;
        let [before, after] = self.edges;
        self.place(self.list, (0, 0), (rooms.left, height));
        self.place(before, (rooms.left, 0), (rooms.left.min(1), height));
        self.place(self.scene, (start, 0), (width, height));
        self.place(after, (right - 1, 0), (rooms.right.min(1), height));
        self.place(self.about, (right, 0), (rooms.right, height - nest));
        self.place(self.nest, (right, height - nest), (rooms.right, nest));
    }

    fn place<T>(&mut self, what: Handle<T>, at: (i32, i32), size: (i32, i32))
    where
        T: Control + DerefMut<Target = ControlBase> + 'static,
    {
        if let Some(what) = self.control_mut(what) {
            what.set_position(at.0, at.1);
            what.set_size(size.0.max(0) as u16, size.1.max(0) as u16);
            what.set_visible(size.0 > 0 && size.1 > 0);
        }
    }

    fn screen(&self) -> Size {
        let size = self.size();
        Size::new(size.width, size.height + BARS)
    }

    fn back_to_writing(&mut self) {
        let scene = self.scene;
        self.request_focus_for_control(scene);
    }

    fn keep_time(&mut self) {
        let pace = pace(&self.desk.read());
        self.desk.read().sleeps.set(pace.is_none());
        if self.pace == pace {
            return;
        }
        let Some(timer) = self.timer() else {
            return;
        };
        match pace {
            Some(pace) => timer.start(pace),
            None => timer.pause(),
        }
        self.pace = pace;
    }
}

fn room_for_ferris(desk: &Desk, width: i32, height: i32) -> i32 {
    let taken = details::rows(desk, Sheet::inner_width(width as u32)).len();
    let nest = HEIGHT as i32;
    if width > 0 && height > taken as i32 + nest {
        nest
    } else {
        0
    }
}

pub fn does(desk: &Shared) {
    while let Some(action) = desk.next_wish() {
        let dialog = desk.write().act(action);
        if let Some(dialog) = dialog {
            dialogs::open(dialog, desk);
        }
    }
}

fn does_quietly(desk: &Shared) {
    while let Some(action) = desk.next_quiet_wish() {
        desk.write().act(action);
    }
}

impl WindowEvents for Main {
    fn on_activate(&mut self) {
        if !self.is_linked && self.bell.is_some() {
            self.is_linked = true;
            BackgroundTask::<News, Reply>::run(listen, self.handle());
        }
        self.follow();
    }

    fn on_layout_changed(&mut self, _: Rect, _: Rect) {
        self.arranged = None;
        self.arrange();
        self.name_the_place();
    }

    fn on_cancel(&mut self) -> ActionRequest {
        ActionRequest::Deny
    }
}

impl BackgroundTaskEvents<News, Reply> for Main {
    fn on_update(&mut self, _: News, _: &BackgroundTask<News, Reply>) -> EventProcessStatus {
        terminal::keep_its_size(self.screen());
        if self.desk.write().hear() {
            self.follow();
        }
        EventProcessStatus::Processed
    }

    fn on_query(&mut self, _: News, _: &BackgroundTask<News, Reply>) -> Reply {
        self.bell.take()
    }
}

impl TimerEvents for Main {
    fn on_update(&mut self, _: u64) -> EventProcessStatus {
        self.desk.write().hear();
        self.follow();
        EventProcessStatus::Processed
    }
}

impl CommandBarEvents for Main {
    fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
        keys(commandbar, &self.desk.read());
    }

    fn on_event(&mut self, command_id: main::Commands) {
        self.pressed(command_id);
    }
}

impl Main {
    fn turn(&mut self, panel: Panel) {
        self.desk.write().turn_panel(panel);
        self.arrange();
        let mut desk = self.desk.write();
        let (wanted, shown) = match panel {
            Panel::Sessions => (desk.saved.shows_sessions, desk.shows_sessions),
            Panel::Details => (desk.saved.shows_details, desk.shows_details),
        };
        let words = match panel {
            Panel::Details if desk.is_chat() => "A chat has no details.",
            Panel::Details if desk.shown.is_none() => "The details show up in a session.",
            _ => "This panel needs a wider window.",
        };
        if wanted && !shown {
            desk.say(words);
        }
    }

    fn pressed(&mut self, command: main::Commands) {
        match pressed(command) {
            Pressed::Does(action) => self.desk.wish(action),
            Pressed::Turns(panel) => self.turn(panel),
        }
        self.follow();
    }
}

impl MenuEvents for Main {
    fn on_command(&mut self, _: Handle<Menu>, _: Handle<menu::Command>, command: main::Commands) {
        self.pressed(command);
    }
}

impl AppBarEvents for Main {
    fn on_update(&self, appbar: &mut AppBar) {
        if let Some(bar) = &self.bar {
            bar.show(appbar);
        }
    }
}

impl SceneEvents for Main {
    fn on_event(&mut self, _: Handle<Scene>, _: scene::Events) -> EventProcessStatus {
        self.follow();
        EventProcessStatus::Processed
    }
}

impl EdgeEvents for Main {
    fn on_event(&mut self, _: Handle<Edge>, event: edge::Events) -> EventProcessStatus {
        self.arrange();
        if let edge::Events::Dropped = event {
            self.back_to_writing();
        }
        EventProcessStatus::Processed
    }
}

impl NestEvents for Main {
    fn on_event(&mut self, _: Handle<Nest>, _: nest::Events) -> EventProcessStatus {
        self.follow();
        self.back_to_writing();
        EventProcessStatus::Processed
    }
}

impl SheetEvents for Main {
    fn on_event(&mut self, handle: Handle<Sheet>, event: sheet::Events) -> EventProcessStatus {
        let scene = self.scene;
        if let sheet::Events::Typed = event {
            let typed = self.control_mut(handle).and_then(Sheet::typed);
            if let (Some(typed), Some(scene)) = (typed, self.control_mut(scene)) {
                scene.types(typed);
            }
        }
        self.back_to_writing();
        self.follow();
        EventProcessStatus::Processed
    }
}
