use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui::{Context, IconData};
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, StandardItem};
use ksni::{Icon, MenuItem, ToolTip};

use crate::platform::desktop::app_icon;
use crate::platform::desktop::tray::{TrayCommand, words};

const SIZES: [u32; 3] = [22, 32, 48];

pub struct Tray {
    shown: Handle<Item>,
    desktop: Arc<AtomicBool>,
    commands: Receiver<TrayCommand>,
}

struct Item {
    pictures: Vec<Icon>,
    desktop: Arc<AtomicBool>,
    commands: Sender<TrayCommand>,
    app: Context,
}

fn alpha_first(icon: IconData) -> Icon {
    let mut data = icon.rgba;
    for dot in data.as_chunks_mut::<4>().0 {
        dot.rotate_right(1);
    }
    Icon {
        width: icon.width.cast_signed(),
        height: icon.height.cast_signed(),
        data,
    }
}

impl Item {
    fn tell(&self, command: TrayCommand) {
        if self.commands.send(command).is_ok() {
            self.app.request_repaint();
        }
    }

    fn line(text: &str, command: TrayCommand) -> MenuItem<Self> {
        let line = StandardItem {
            label: text.into(),
            activate: Box::new(move |item: &mut Self, _| item.tell(command)),
            ..Default::default()
        };
        line.into()
    }
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        words::NAME.into()
    }

    fn title(&self) -> String {
        words::NAME.into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        self.pictures.clone()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: words::NAME.into(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _: i32, _: i32, _: Option<String>) {
        self.tell(TrayCommand::Show);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let desktop = CheckmarkItem {
            label: words::DESKTOP.into(),
            checked: self.desktop.load(Ordering::Relaxed),
            activate: Box::new(|item: &mut Self, _| {
                let on = !item.desktop.fetch_xor(true, Ordering::Relaxed);
                item.tell(TrayCommand::DesktopFerris(on));
            }),
            ..Default::default()
        };
        vec![
            Self::line(words::OPEN, TrayCommand::Show),
            Self::line(words::NEW, TrayCommand::NewSession),
            MenuItem::Separator,
            desktop.into(),
            MenuItem::Separator,
            Self::line(words::QUIT, TrayCommand::Quit),
        ]
    }
}

impl Tray {
    pub fn new(ctx: &Context, desktop_ferris: bool) -> Result<Self, String> {
        let pictures = SIZES.into_iter().filter_map(app_icon::of_size);
        let desktop = Arc::new(AtomicBool::new(desktop_ferris));
        let (tell, commands) = mpsc::channel();
        let item = Item {
            pictures: pictures.map(alpha_first).collect(),
            desktop: desktop.clone(),
            commands: tell,
            app: ctx.clone(),
        };
        let shown = item.spawn().map_err(|err| err.to_string())?;
        Ok(Self {
            shown,
            desktop,
            commands,
        })
    }

    pub fn poll(&self) -> Vec<TrayCommand> {
        self.commands.try_iter().collect()
    }

    pub fn sync_desktop_ferris(&self, on: bool) {
        if self.desktop.swap(on, Ordering::Relaxed) != on {
            self.shown.update(|_| {});
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_starts_with_how_solid_each_dot_is() {
        let icon = alpha_first(IconData {
            rgba: vec![1, 2, 3, 4, 5, 6, 7, 8],
            width: 2,
            height: 1,
        });
        assert_eq!(icon.data, [4, 1, 2, 3, 8, 5, 6, 7]);
        assert_eq!((icon.width, icon.height), (2, 1));
    }
}
