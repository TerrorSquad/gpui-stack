//! The ☰ menu: on every system but macOS, a **Menu** button at the sidebar's foot (and F10, `app.menu`) opens a popup
//! with one submenu per `actions::MENU_BAR` entry, so Linux gets every command a Mac has in its menu bar. The rows are
//! `actions::menu`'s: the same labels, keys and separators, greyed where nothing handles them now. A command added to
//! `MENU_BAR` reaches both systems by that one row. On macOS the button isn't drawn and `app.menu` has no handler.

use crate::actions::{self, MENU_BAR};
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::{App, Entity, FocusHandle, OperatingSystem, Subscription, Window};
use std::rc::Rc;

/// The registry id the button and F10 run.
pub const ACTION: &str = "app.menu";

/// The button's element id (and its Show me anchor's).
pub const BUTTON: &str = "app-menu";

/// Whether a system gets the ☰ button: every one but macOS, which has its menu bar.
#[must_use]
pub fn shown_on(os: OperatingSystem) -> bool {
    os != OperatingSystem::Mac
}

/// Whether this build draws the ☰ button and handles `app.menu`.
#[must_use]
pub fn shown() -> bool {
    shown_on(if cfg!(target_os = "macos") {
        OperatingSystem::Mac
    } else {
        OperatingSystem::Linux
    })
}

/// The menu while it is open.
pub struct Open {
    pub menu: Entity<PopupMenu>,
    /// What had the keyboard when it opened: the rows run there, and closing it gives the keyboard back there.
    pub target: FocusHandle,
    /// Its dismissal's watch, dropped with it.
    pub dismissed: Subscription,
}

/// The menu for what has the keyboard now (`target`): one submenu per `MENU_BAR` entry, in order. A row is greyed
/// when nothing handles its action now (read here, before the menu takes the keyboard).
pub fn build(target: &FocusHandle, window: &mut Window, cx: &mut App) -> Entity<PopupMenu> {
    let enabled: Rc<Vec<&'static str>> = Rc::new(actions::available(window, cx).iter().map(|d| d.id).collect());
    let target = target.clone();
    crate::qa::begin_menu();
    PopupMenu::build(window, cx, move |menu, window, cx| {
        let mut menu = menu.action_context(target.clone());
        for (name, ids) in MENU_BAR {
            let (target, enabled) = (target.clone(), enabled.clone());
            menu = menu.submenu(*name, window, cx, move |m, _, _| {
                actions::menu(m, ids, &target, |id| enabled.contains(&id))
            });
        }
        menu
    })
}
