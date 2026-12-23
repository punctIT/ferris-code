use std::sync::mpsc::{self, Receiver};

use eframe::egui::Context;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Show,
    NewSession,
    DesktopFerris(bool),
    Quit,
}

#[derive(Debug, Clone, Copy)]
enum Raw {
    Show,
    NewSession,
    DesktopFerris,
    Quit,
}

const OPEN: &str = "open";
const NEW: &str = "new-session";
const DESKTOP: &str = "desktop-ferris";
const QUIT: &str = "quit";

pub struct Tray {
    _icon: TrayIcon,
    desktop: CheckMenuItem,
    rx: Receiver<Raw>,
}

impl Tray {
    pub fn new(ctx: &Context, desktop_ferris: bool) -> Result<Self, String> {
        let icon = crate::platform::desktop::app_icon::of_size(32)
            .ok_or("the tray icon image doesn't decode")?;
        let icon =
            Icon::from_rgba(icon.rgba, icon.width, icon.height).map_err(|e| e.to_string())?;

        let desktop =
            CheckMenuItem::with_id(DESKTOP, "Ferris on the desktop", true, desktop_ferris, None);
        let menu = Menu::new();
        menu.append_items(&[
            &MenuItem::with_id(OPEN, "Open ferris-code", true, None),
            &MenuItem::with_id(NEW, "New session", true, None),
            &PredefinedMenuItem::separator(),
            &desktop,
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(QUIT, "Quit ferris-code", true, None),
        ])
        .map_err(|e| e.to_string())?;

        let icon = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip("ferris-code")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| e.to_string())?;

        let (tx, rx) = mpsc::channel();
        let (clicks, wake) = (tx.clone(), ctx.clone());
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            let open = matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            );
            if open && clicks.send(Raw::Show).is_ok() {
                wake.request_repaint();
            }
        }));
        let wake = ctx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let raw = match event.id.as_ref() {
                OPEN => Raw::Show,
                NEW => Raw::NewSession,
                DESKTOP => Raw::DesktopFerris,
                QUIT => Raw::Quit,
                _ => return,
            };
            if tx.send(raw).is_ok() {
                wake.request_repaint();
            }
        }));

        Ok(Self {
            _icon: icon,
            desktop,
            rx,
        })
    }

    pub fn poll(&self) -> Vec<TrayCommand> {
        self.rx
            .try_iter()
            .map(|raw| match raw {
                Raw::Show => TrayCommand::Show,
                Raw::NewSession => TrayCommand::NewSession,
                Raw::DesktopFerris => TrayCommand::DesktopFerris(self.desktop.is_checked()),
                Raw::Quit => TrayCommand::Quit,
            })
            .collect()
    }

    pub fn sync_desktop_ferris(&self, on: bool) {
        if self.desktop.is_checked() != on {
            self.desktop.set_checked(on);
        }
    }
}
