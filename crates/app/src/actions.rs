//! The action registry (docs/adr/0004): every user action with a stable id, a label, a sentence, its default keys
//! and the GPUI action that runs it. Key bindings, the menu bar, icon buttons' tooltips, the palette and Settings'
//! Keys all read this one table. Whether an action is available is GPUI's dispatch tree: some element on the
//! focus path handles it.
//!
//! A new user action is a row here first. Its id is a contract (`prefs.json` `keys` names it): renaming one needs
//! a migration.

// the `Action` derive names `gpui::…`; the kit answers to that name
extern crate gpui_kit as gpui;

use gpui_kit::assets::IconName;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::{
    Action, App, FocusHandle, Global, KeyBinding, KeyBindingContextPredicate, KeyContext, Keystroke, Menu, MenuItem,
    OperatingSystem, Unbind, Window, actions,
};
use std::collections::BTreeMap;
use std::rc::Rc;

actions!(
    app,
    [
        Quit,
        GoNotes,
        OpenSettings,
        OpenAbout,
        Help,
        Palette,
        Back,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        AppMenu,
        TakeTour,
        ShowTips
    ]
);
actions!(notes, [NewNote, DeleteNote, FocusSearch]);
actions!(edit, [Undo, Redo]);

/// The root's key context: actions bound "everywhere" are bound in it.
pub const WORKSPACE: &str = "Workspace";

/// What an action is about: its section in Settings' Keys and the menus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    App,
    Notes,
    Edit,
    View,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::App, Group::Notes, Group::Edit, Group::View];

    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Group::App => "Everywhere",
            Group::Notes => "Notes",
            Group::Edit => "Editing",
            Group::View => "View",
        }
    }
}

/// The screens, as the registry knows them (`ActionDef::applies`): where an action is relevant, for the
/// reachability check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenKind {
    Notes,
    Settings,
}

const EVERYWHERE: &[ScreenKind] = &[ScreenKind::Notes, ScreenKind::Settings];

pub struct ActionDef {
    /// "notes.new": the stable contract (saved key overrides name it).
    pub id: &'static str,
    /// "New note": menus, tooltips, the palette.
    pub label: &'static str,
    /// One plain sentence: the palette and the tooltips.
    pub description: &'static str,
    /// Default keystrokes in GPUI syntax ("secondary-n": cmd on macOS, ctrl elsewhere).
    pub keys: &'static [&'static str],
    /// The key context the keys are bound in.
    pub context: &'static str,
    pub group: Group,
    pub icon: Option<IconName>,
    /// It opens a dialog before anything happens: its label ends in `…` (the copy lint).
    pub opens_dialog: bool,
    /// Where it is relevant.
    pub applies: &'static [ScreenKind],
    /// The dispatch path: `window.dispatch_action((def.make)(), cx)`.
    pub make: fn() -> Box<dyn Action>,
}

/// Whether a label ends in `…`: an action that opens a dialog says so in its label.
const fn ends_in_ellipsis(label: &str) -> bool {
    let (b, e) = (label.as_bytes(), "…".as_bytes());
    b.len() >= 3 && b[b.len() - 3] == e[0] && b[b.len() - 2] == e[1] && b[b.len() - 1] == e[2]
}

macro_rules! table {
    ($($id:literal => $action:expr, $group:ident, [$($key:literal),*], $icon:expr, $applies:expr,
       $label:literal, $description:literal;)*) => {
        pub static ACTIONS: &[ActionDef] = &[$(ActionDef {
            id: $id,
            label: $label,
            description: $description,
            keys: &[$($key),*],
            context: WORKSPACE,
            group: Group::$group,
            icon: $icon,
            opens_dialog: ends_in_ellipsis($label),
            applies: $applies,
            make: || Box::new($action),
        }),*];
    };
}

table! {
    "app.quit" => Quit, App, ["secondary-q"], None, EVERYWHERE,
        "Quit", "Closes the app.";
    "app.notes" => GoNotes, App, ["secondary-1"], Some(IconName::StickyNote), EVERYWHERE,
        "Notes", "Shows your notes.";
    "app.settings" => OpenSettings, App, ["secondary-,"], Some(IconName::Settings), EVERYWHERE,
        "Settings", "Opens Settings.";
    "app.about" => OpenAbout, App, [], Some(IconName::Info), EVERYWHERE,
        "About", "Shows the version and the licence.";
    "app.help" => Help, App, ["f1"], Some(IconName::CircleQuestionMark), EVERYWHERE,
        "Help", "Opens the guide on the website, in your browser.";
    "app.palette" => Palette, App, ["secondary-k", "secondary-shift-p"], None, EVERYWHERE,
        "Command palette", "Finds and runs any action by name.";
    "app.menu" => AppMenu, App, ["f10"], Some(IconName::Menu), EVERYWHERE,
        "Menu", "Opens the menu of every command, with its keys (macOS has its menu bar instead).";
    "app.tour" => TakeTour, App, [], None, EVERYWHERE,
        "Take the tour", "Shows where things are, one control at a time.";
    "app.show_tips" => ShowTips, App, [], None, &[ScreenKind::Settings],
        "Show tips again", "Shows each screen's first-time tip again the next time you open it.";
    "app.back" => Back, App, ["escape"], None, &[ScreenKind::Settings],
        "Back", "Closes the palette, or goes back to your notes.";
    "notes.new" => NewNote, Notes, ["secondary-n"], Some(IconName::Plus), &[ScreenKind::Notes],
        "New note", "Starts a new, empty note.";
    "notes.delete" => DeleteNote, Notes, ["secondary-backspace"], Some(IconName::Trash), &[ScreenKind::Notes],
        "Delete note", "Deletes the open note. Undo brings it back.";
    "notes.search" => FocusSearch, Notes, ["secondary-f"], Some(IconName::Search), &[ScreenKind::Notes],
        "Search notes", "Puts the cursor in the search box.";
    "edit.undo" => Undo, Edit, ["secondary-z"], Some(IconName::Undo), &[ScreenKind::Notes],
        "Undo", "Takes back the last change.";
    "edit.redo" => Redo, Edit, ["secondary-shift-z"], Some(IconName::Redo), &[ScreenKind::Notes],
        "Redo", "Makes the change you took back again.";
    "app.zoom_in" => ZoomIn, View, ["secondary-=", "secondary-+"], None, EVERYWHERE,
        "Zoom in", "Makes everything in the window bigger.";
    "app.zoom_out" => ZoomOut, View, ["secondary--"], None, EVERYWHERE,
        "Zoom out", "Makes everything in the window smaller.";
    "app.zoom_reset" => ZoomReset, View, ["secondary-0"], None, EVERYWHERE,
        "Actual size", "Puts the window's zoom back to 100 %.";
}

/// Actions whose keys are never overridden (Settings › Keys shows them read only): the way out must always work.
/// Each holds an `APP_KEYS` key (`fixed_actions_hold_app_keys`).
const FIXED: [&str; 2] = ["app.quit", "app.back"];

/// Whether action `id`'s keys are fixed: `FIXED`.
#[must_use]
pub fn is_fixed(id: &str) -> bool {
    FIXED.contains(&id)
}

/// The app's own keys, working on every screen: Quit and Back. No override may hold one, so the way out is always the
/// first press. This is the one list: an app-level key added later joins it here, never a second check.
pub const APP_KEYS: [&str; 2] = ["secondary-q", "escape"];

/// Whether `key` is one of `APP_KEYS`.
#[must_use]
pub fn is_app_key(key: &str) -> bool {
    APP_KEYS.iter().any(|k| same_key(k, key))
}

/// gpui-kit's text field context.
const TEXT_FIELD: &str = "Input";

/// Every keystroke the text fields bind, as the keymap had them before the app's own were added (`learn_field_keys`).
static FIELD_KEYS: std::sync::OnceLock<Vec<(gpui_kit::Modifiers, String)>> = std::sync::OnceLock::new();

/// Reads the text fields' own keys from the keymap: called once, after gpui-kit binds its fields and before the app
/// binds anything.
pub fn learn_field_keys(cx: &App) {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    let keys = keymap
        .bindings()
        .filter(|b| {
            b.predicate().is_some_and(|p| {
                p.to_string()
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|w| w == TEXT_FIELD)
            })
        })
        .filter_map(|b| match b.keystrokes() {
            [k] => Some((*k.modifiers(), k.key().to_string())),
            _ => None,
        })
        .collect();
    let _ = FIELD_KEYS.set(keys);
}

/// A text field's own keys: Backspace, Delete, Enter, Tab, the arrows, Home, End, Page Up and Down, and whatever else
/// the fields bind (`learn_field_keys`: Ctrl-A, Ctrl-C, Ctrl-Z, ...). An override may not take one: with the cursor
/// in a field the field has it, so the key would seem to work only sometimes.
#[must_use]
pub fn is_field_key(key: &str) -> bool {
    let Some((m, k)) = canon(key) else { return false };
    let learned = FIELD_KEYS
        .get()
        .is_some_and(|all| all.iter().any(|(fm, fk)| *fm == m && *fk == k));
    learned
        || (!m.control
            && !m.alt
            && !m.platform
            && matches!(
                k.as_str(),
                "backspace"
                    | "delete"
                    | "enter"
                    | "tab"
                    | "left"
                    | "right"
                    | "up"
                    | "down"
                    | "home"
                    | "end"
                    | "pageup"
                    | "pagedown"
            ))
}

fn host_os() -> OperatingSystem {
    if cfg!(target_os = "macos") {
        OperatingSystem::Mac
    } else {
        OperatingSystem::Linux
    }
}

/// A key as the host reads it, so two spellings of one key compare equal ("secondary-q" and "ctrl-q" on Linux).
fn canon(key: &str) -> Option<(gpui_kit::Modifiers, String)> {
    Keystroke::parse_with_os(key, host_os())
        .ok()
        .map(|k| (k.modifiers, k.key))
}

/// Whether two keys in GPUI syntax are one key on this platform.
#[must_use]
pub fn same_key(a: &str, b: &str) -> bool {
    canon(a).is_some_and(|a| Some(a) == canon(b))
}

/// The menu bar: (title, ids), `"-"` a separator.
pub const MENU_BAR: &[(&str, &[&str])] = &[
    ("GPUI Stack", &["app.about", "-", "app.settings", "-", "app.quit"]),
    ("Notes", &["notes.new", "notes.delete", "-", "notes.search"]),
    ("Edit", &["edit.undo", "edit.redo"]),
    (
        "View",
        &["app.palette", "-", "app.zoom_in", "app.zoom_out", "app.zoom_reset"],
    ),
    ("Help", &["app.help", "app.tour"]),
];

/// A popup menu of registry ids (`"-"` a separator): each row runs its action on `target`, shows its keys, and is
/// greyed when `enabled` says nothing handles it now. A separator at an end or beside another goes. The rows are noted
/// for the QA registry.
#[must_use]
pub fn menu(menu: PopupMenu, ids: &[&str], target: &FocusHandle, enabled: impl Fn(&str) -> bool) -> PopupMenu {
    let mut rows: Vec<Option<&'static ActionDef>> = Vec::new();
    for id in ids {
        match find(id) {
            Some(d) => rows.push(Some(d)),
            None if rows.last().is_some_and(Option::is_some) => rows.push(None),
            None => {}
        }
    }
    if rows.last().is_some_and(Option::is_none) {
        rows.pop();
    }
    rows.into_iter()
        .fold(menu.action_context(target.clone()), |m, row| match row {
            Some(d) => {
                crate::qa::note_menu(d.id, d.label);
                m.menu_with_disabled(d.label, (d.make)(), !enabled(d.id))
            }
            None => m.separator(),
        })
}

#[must_use]
pub fn find(id: &str) -> Option<&'static ActionDef> {
    ACTIONS.iter().find(|d| d.id == id)
}

#[must_use]
pub fn menus() -> Vec<Menu> {
    MENU_BAR
        .iter()
        .map(|(name, ids)| {
            let items: Vec<MenuItem> = ids
                .iter()
                .map(|id| match find(id) {
                    Some(d) => MenuItem::Action {
                        name: d.label.into(),
                        action: (d.make)(),
                        os_action: None,
                        checked: false,
                        disabled: false,
                    },
                    None => MenuItem::separator(),
                })
                .collect();
            Menu::new(*name).items(items)
        })
        .collect()
}

#[allow(clippy::unnecessary_wraps)] // the shape `KeyBinding::load` takes
fn context(d: &ActionDef) -> Option<Rc<KeyBindingContextPredicate>> {
    Some(Rc::new(
        KeyBindingContextPredicate::parse(d.context).expect("a context name"),
    ))
}

/// Every default binding in the table.
#[must_use]
pub fn bindings(cx: &App) -> Vec<KeyBinding> {
    ACTIONS
        .iter()
        .flat_map(|d| d.keys.iter().map(move |k| (d, *k)))
        .map(|(d, key)| KeyBinding::load(key, (d.make)(), context(d), false, None, cx).expect("the table's keys parse"))
        .collect()
}

/// Key overrides from `prefs.json` `keys`: action id to its keys (an empty list unbinds it).
pub type Overrides = BTreeMap<String, Vec<String>>;

/// The keys `def` has under `o`: its override's keys that parse and are neither an app key nor a field key, else
/// its defaults.
#[must_use]
pub fn keys_of<'a>(def: &'a ActionDef, o: &'a Overrides) -> Vec<&'a str> {
    let Some(list) = o.get(def.id).filter(|_| !is_fixed(def.id)) else {
        return def.keys.to_vec();
    };
    let ok: Vec<&str> = list
        .iter()
        .map(String::as_str)
        .filter(|k| parses(k) && !is_app_key(k) && !is_field_key(k))
        .collect();
    if ok.is_empty() && !list.is_empty() {
        def.keys.to_vec()
    } else {
        ok
    }
}

fn parses(key: &str) -> bool {
    !key.contains(' ')
        && [OperatingSystem::Mac, OperatingSystem::Linux]
            .into_iter()
            .all(|os| Keystroke::parse_with_os(key, os).is_ok())
}

struct Applied(Overrides);

impl Global for Applied {}

/// Applies `o` over the defaults: each changed action's default keys are masked from that action only (`Unbind`,
/// never a window-wide `NoAction`) and its own keys bound; overrides applied before are taken back first.
pub fn rebind(o: &Overrides, cx: &mut App) {
    let before = cx.try_global::<Applied>().map_or_else(Overrides::new, |a| a.0.clone());
    if before.is_empty() && o.is_empty() {
        return;
    }
    let unbind = |d: &ActionDef| -> Box<dyn Action> { Box::new(Unbind((d.make)().name().into())) };
    let mut all: Vec<KeyBinding> = Vec::new();
    for d in ACTIONS.iter().filter(|d| before.contains_key(d.id)) {
        all.extend(
            keys_of(d, &before)
                .into_iter()
                .filter_map(|k| KeyBinding::load(k, unbind(d), context(d), false, None, cx).ok()),
        );
    }
    all.extend(bindings(cx));
    let changed = || ACTIONS.iter().filter(|d| o.contains_key(d.id) && !is_fixed(d.id));
    for d in changed() {
        for k in d.keys {
            all.extend(KeyBinding::load(k, unbind(d), context(d), false, None, cx).ok());
        }
    }
    for d in changed() {
        for k in keys_of(d, o) {
            all.extend(KeyBinding::load(k, (d.make)(), context(d), false, None, cx).ok());
        }
    }
    cx.bind_keys(all);
    cx.set_global(Applied(o.clone()));
}

fn is_available(action: &dyn Action, window: &Window, cx: &mut App) -> bool {
    window.is_action_available(action, cx) || cx.is_action_available(action)
}

/// Runs the action `id` when something handles it here; false when nothing does.
pub fn run(id: &str, window: &mut Window, cx: &mut App) -> bool {
    let Some(def) = find(id) else { return false };
    let action = (def.make)();
    if !is_available(action.as_ref(), window, cx) {
        return false;
    }
    window.dispatch_action(action, cx);
    true
}

/// The actions something handles here, now: what the palette lists.
pub fn available(window: &Window, cx: &mut App) -> Vec<&'static ActionDef> {
    ACTIONS
        .iter()
        .filter(|d| is_available((d.make)().as_ref(), window, cx))
        .collect()
}

/// The keys bound to `def` now, as the platform writes them ("⌘N", "Ctrl+N"), space-separated.
#[must_use]
pub fn keys_now(def: &ActionDef, window: &Window) -> String {
    let context = KeyContext::parse(def.context).unwrap_or_default();
    let mut keys: Vec<String> = Vec::new();
    for binding in window.bindings_for_action_in_context((def.make)().as_ref(), context) {
        let [stroke] = binding.keystrokes() else { continue };
        let key = Keystroke {
            modifiers: *stroke.modifiers(),
            key: stroke.key().into(),
            key_char: None,
        };
        let text = Kbd::format(&key);
        if !keys.contains(&text) {
            keys.push(text);
        }
    }
    keys.join(" ")
}

#[must_use]
pub fn keys_for(id: &str, window: &Window) -> String {
    find(id).map_or_else(String::new, |d| keys_now(d, window))
}

/// `fill_keys` for plain text (a hint, the welcome, a tour step): the keys as the platform writes them, no backticks.
#[must_use]
pub fn fill_keys_plain(text: &str, keys_of: impl Fn(&str) -> String) -> String {
    fill_keys(text, keys_of).replace('`', "")
}

/// `text` with each `{key:<id>}` replaced by the keys bound to that action now, in backticks: Text in the app
/// never writes a key out, so a rebinding is never contradicted by it.
#[must_use]
pub fn fill_keys(text: &str, keys_of: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("{key:") {
        let Some(end) = rest[at..].find('}') else { break };
        out.push_str(&rest[..at]);
        let keys: Vec<String> = keys_of(&rest[at + 5..at + end])
            .split_whitespace()
            .map(|k| format!("`{k}`"))
            .collect();
        out.push_str(&keys.join(" or "));
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    out
}
