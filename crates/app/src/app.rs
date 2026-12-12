//! The root view: the sidebar, the screens, the palette over them, and the one place the notes change
//! (`apply_edit`). The example domain is notes; the shape is what to keep: state in one entity, every change an
//! `Edit` through `apply_edit` (which records its undo), disk work off the UI thread, every action a registry row
//! handled here with `on_action`.

use crate::actions::{
    self, AppMenu, Back, DeleteNote, FocusSearch, GoNotes, Help, NewNote, OpenAbout, OpenSettings, Palette, Quit, Redo,
    ShowTips, TakeTour, Undo, WORKSPACE, ZoomIn, ZoomOut, ZoomReset,
};
use crate::chrome;
use crate::look::{self, Zoom};
use crate::prefs::Prefs;
use crate::qa::{self, Kind};
use crate::showme::{self, Place, Ring, Seen};
use crate::tour_view::{TourDrawn, Touring};
use crate::undo::Undo as History;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Bounds, Context, DismissEvent, Entity, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseDownEvent, ParentElement as _, Pixels, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, Task, TestSupportExt as _, Window,
    WindowAppearance, anchored, deferred, div, point, px, rems,
};
use gpui_stack_core::edits::Edit;
use gpui_stack_core::notes::{Note, Notes};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The window's title: the app's name and nothing about what is open.
pub const TITLE: &str = gpui_stack_core::APP_NAME;

/// The environment, passed in so tests never read the real one.
pub type Env = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Notes,
    Settings(SettingsPage),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    Appearance,
    Keys,
    About,
}

impl SettingsPage {
    pub const ALL: [SettingsPage; 3] = [SettingsPage::Appearance, SettingsPage::Keys, SettingsPage::About];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            SettingsPage::Appearance => "Appearance",
            SettingsPage::Keys => "Keys",
            SettingsPage::About => "About",
        }
    }
}

pub struct GpuiStackApp {
    /// The data folder; none when there is no home to put it in.
    pub data: Option<PathBuf>,
    pub notes: Notes,
    pub prefs: Prefs,
    pub screen: Screen,
    /// The open note.
    pub selected: Option<u64>,
    pub undo: History,
    /// What the last edit did, with Undo beside it.
    pub toast: Option<String>,
    /// Appearance's values a **Reset to defaults** replaced, while its toast is the newest change: Undo puts them
    /// back (not an edit, so not on the undo stack).
    pub reset: Option<crate::look::Look>,
    /// Settings › About shows the third-party licence list (memory only).
    pub third_party: bool,
    /// Something went wrong that the owner should know (a file that wouldn't read or write).
    pub problem: Option<String>,
    pub search: Entity<InputState>,
    pub title: Entity<InputState>,
    pub body: Entity<TextareaState>,
    /// The palette's field while it is open.
    pub palette: Option<Entity<InputState>>,
    pub system: WindowAppearance,
    /// The "Updated to" card is up: this version is newer than the one `prefs.json` `lastVersion` names.
    pub whats_new: bool,
    /// The tour on screen (memory only).
    pub tour: Option<Touring>,
    /// Show me's ring: the control it points at, until when.
    pub ring: Option<Ring>,
    ring_timer: Option<Task<()>>,
    /// The ☰ menu while it is open.
    pub app_menu: Option<crate::app_menu::Open>,
    /// Where the ☰ button was drawn last frame: the menu opens above it.
    menu_at: Option<Bounds<Pixels>>,
    /// A press on the ☰ button while its menu was open: the press closed it, and the click mustn't open it again.
    menu_press: bool,
    focus: FocusHandle,
    /// The last save generation written: saves run off the UI thread, and an older one never lands after a newer.
    saved: Arc<Mutex<u64>>,
    generation: u64,
    subscriptions: Vec<Subscription>,
}

impl GpuiStackApp {
    pub fn new(env: &Env, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let data = gpui_stack_core::paths::data_dir(&|k| env(k));
        let mut problem = None;
        let (notes, prefs) = if let Some(dir) = &data {
            (
                Notes::load(dir).unwrap_or_else(|e| {
                    problem = Some(e.to_string());
                    Notes::default()
                }),
                Prefs::load(dir).unwrap_or_else(|e| {
                    problem = Some(e.to_string());
                    Prefs::default()
                }),
            )
        } else {
            problem = Some("There is no folder to keep notes in: set GPUI_STACK_DATA_DIR".into());
            (Notes::default(), Prefs::default())
        };
        let system = window.appearance();
        let mut prefs = prefs;
        let running = env!("CARGO_PKG_VERSION");
        // the welcome first: a data folder that never saw it gets it, and the update card waits for the next update
        let whats_new = prefs.welcomed && gpui_stack_core::update::updated(prefs.last_version.as_deref(), running);
        if prefs.last_version.is_none() {
            // a first run missed nothing: remembered, and written with the next save (starting writes nothing)
            prefs.last_version = Some(running.into());
        }
        look::apply(prefs.appearance.clone(), system, cx);
        actions::rebind(&prefs.keys, cx);
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search notes"));
        let title = cx.new(|cx| InputState::new(window, cx).placeholder("Title"));
        let body = cx.new(|cx| TextareaState::new(window, cx).placeholder("Write here"));
        let subscriptions = vec![
            cx.subscribe_in(&search, window, |_, _, e: &InputEvent, _, cx| {
                if matches!(e, InputEvent::Change) {
                    cx.notify();
                }
            }),
            // a note's text is one edit per visit to the field, not one per keystroke
            cx.subscribe_in(&title, window, |app, _, e: &InputEvent, _, cx| {
                if matches!(e, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                    app.commit(cx);
                }
            }),
            cx.subscribe_in(&body, window, |app, _, e: &InputEvent, _, cx| {
                if matches!(e, InputEvent::Blur) {
                    app.commit(cx);
                }
            }),
            cx.observe_window_appearance(window, |app, window, cx| {
                app.system = window.appearance();
                look::apply(app.prefs.appearance.clone(), app.system, cx);
            }),
        ];
        let mut app = Self {
            data,
            notes,
            prefs,
            screen: Screen::Notes,
            selected: None,
            undo: History::default(),
            toast: None,
            reset: None,
            third_party: false,
            problem,
            search,
            title,
            body,
            palette: None,
            system,
            whats_new,
            tour: None,
            ring: None,
            ring_timer: None,
            app_menu: None,
            menu_at: None,
            menu_press: false,
            focus: cx.focus_handle(),
            saved: Arc::new(Mutex::new(0)),
            generation: 0,
            subscriptions,
        };
        let first = app.notes.search("").first().map(|n| n.id);
        app.select(first, window, cx);
        app
    }

    /// The notes the list shows: the search box's words, newest first.
    #[must_use]
    pub fn listed(&self, cx: &App) -> Vec<Note> {
        let query = self.search.read(cx).value();
        self.notes.search(&query).into_iter().cloned().collect()
    }

    /// Applies one edit: the notes change, its inverse is recorded for undo, a toast says what it did, and the notes
    /// are saved off the UI thread. Every change the window makes goes through here.
    pub fn apply_edit(&mut self, edit: Edit, cx: &mut Context<Self>) {
        self.reset = None;
        let label = edit.describe();
        match edit.apply(&mut self.notes) {
            Ok(inverse) => {
                self.undo.record(label.clone(), inverse);
                self.toast = Some(label);
                self.save(cx);
            }
            Err(e) => self.toast = Some(e.to_string()),
        }
        cx.notify();
    }

    /// The notes as they are now, written in the background. Saves are numbered: one that finishes after a newer
    /// one was written is dropped.
    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.data.clone() else { return };
        self.generation += 1;
        let (generation, notes, saved) = (self.generation, self.notes.clone(), self.saved.clone());
        let write = cx.background_spawn(async move {
            let mut last = saved.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if generation <= *last {
                return Ok(());
            }
            let result = notes.save(&dir);
            *last = generation;
            result
        });
        cx.spawn(async move |app, cx| {
            if let Err(e) = write.await {
                let _ = app.update(cx, |app, cx| {
                    app.problem = Some(e.to_string());
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn save_prefs(&mut self) {
        if let Some(dir) = &self.data
            && let Err(e) = self.prefs.save(dir)
        {
            self.problem = Some(e.to_string());
        }
    }

    /// The open note's fields, kept as one edit when they changed.
    pub fn commit(&mut self, cx: &mut Context<Self>) {
        let Some(note) = self.selected.and_then(|id| self.notes.get(id)).cloned() else {
            return;
        };
        let title = self.title.read(cx).value().to_string();
        let body = self.body.read(cx).value().to_string();
        if note.title != title || note.body != body {
            let updated = self.next_stamp();
            self.apply_edit(
                Edit::Replace(Note {
                    title,
                    body,
                    updated,
                    ..note
                }),
                cx,
            );
        }
    }

    /// A stamp after every note's: the list's "newest first" without reading a clock.
    fn next_stamp(&self) -> u64 {
        self.notes.notes.iter().map(|n| n.updated + 1).max().unwrap_or(1)
    }

    /// Opens note `id` (none: no note), keeping the one that was open first.
    pub fn select(&mut self, id: Option<u64>, window: &mut Window, cx: &mut Context<Self>) {
        self.commit(cx);
        self.selected = id.filter(|id| self.notes.get(*id).is_some());
        self.refresh_fields(window, cx);
        cx.notify();
    }

    /// The fields show the open note as stored (after a select, an undo or a redo).
    fn refresh_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // with no note open the editor goes, and a field focused in it would leave keys reaching nothing
        if self.selected.is_none() {
            self.focus.focus(window, cx);
        }
        let note = self.selected.and_then(|id| self.notes.get(id)).cloned();
        let (title, body) = note.map_or_else(Default::default, |n| (n.title, n.body));
        self.title.update(cx, |s, cx| s.set_value(title, window, cx));
        self.body.update(cx, |s, cx| s.set_value(body, window, cx));
    }

    pub fn new_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit(cx);
        self.screen = Screen::Notes;
        let note = Note {
            id: self.notes.take_id(),
            title: String::new(),
            body: String::new(),
            updated: self.next_stamp(),
        };
        let id = note.id;
        self.apply_edit(Edit::Add(note), cx);
        self.select(Some(id), window, cx);
        self.title.update(cx, |s, cx| s.focus(window, cx));
    }

    pub fn delete_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.selected else { return };
        self.commit(cx);
        let listed = self.listed(cx);
        let at = listed.iter().position(|n| n.id == id);
        let next = at.and_then(|i| {
            listed
                .get(i + 1)
                .or_else(|| i.checked_sub(1).and_then(|j| listed.get(j)))
        });
        let next = next.map(|n| n.id);
        self.apply_edit(Edit::Remove(id), cx);
        self.selected = None;
        self.select(next, window, cx);
    }

    /// Settings › Appearance's **Reset to defaults**: the look a new data folder has, through the rows' own setter;
    /// the toast's Undo (or the Undo key while it shows) puts back what it replaced.
    pub fn reset_appearance(&mut self, cx: &mut Context<Self>) {
        let fresh = crate::look::Look::default();
        if self.prefs.appearance == fresh {
            return;
        }
        self.reset = Some(std::mem::replace(&mut self.prefs.appearance, fresh));
        self.toast = Some("Reset Appearance to its defaults".into());
        self.set_look(cx);
    }

    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // a reset isn't an edit on the stack: while its toast shows it is the newest change, and Undo takes it back,
        // never the edit before it
        if let Some(before) = self.reset.take() {
            self.prefs.appearance = before;
            self.toast = Some("Put Appearance back".into());
            self.set_look(cx);
            return;
        }
        self.commit(cx);
        let Some((label, edit)) = self.undo.take_undo() else {
            return;
        };
        match edit.apply(&mut self.notes) {
            Ok(inverse) => {
                self.undo.undid(label.clone(), inverse);
                self.toast = Some(format!("Undid: {label}"));
                self.save(cx);
            }
            Err(e) => self.toast = Some(e.to_string()),
        }
        self.after_history(window, cx);
    }

    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset = None;
        self.commit(cx);
        let Some((label, edit)) = self.undo.take_redo() else {
            return;
        };
        match edit.apply(&mut self.notes) {
            Ok(inverse) => {
                self.undo.redid(label.clone(), inverse);
                self.toast = Some(format!("Redid: {label}"));
                self.save(cx);
            }
            Err(e) => self.toast = Some(e.to_string()),
        }
        self.after_history(window, cx);
    }

    fn after_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected.is_none_or(|id| self.notes.get(id).is_none()) {
            self.selected = self.notes.search("").first().map(|n| n.id);
        }
        self.refresh_fields(window, cx);
        cx.notify();
    }

    pub fn set_zoom(&mut self, zoom: Zoom, cx: &mut Context<Self>) {
        self.prefs.appearance.zoom = zoom;
        self.set_look(cx);
    }

    /// The update card's **What's new** (`open`: this version's notes on the site, in the browser) or **Dismiss**:
    /// either way this version counts as seen.
    pub fn whats_new_done(&mut self, open: bool, cx: &mut Context<Self>) {
        let running = env!("CARGO_PKG_VERSION");
        self.whats_new = false;
        self.prefs.last_version = Some(running.into());
        self.save_prefs();
        if open {
            crate::site::open(&format!("whats-new#{running}"), cx);
        }
        cx.notify();
    }

    /// After an update, once: "Updated to <version>", with **What's new** and **Dismiss**.
    fn updated_card(cx: &mut Context<Self>) -> AnyElement {
        chrome::banner(
            "whats-new-notice",
            IconName::Info,
            format!("Updated to {}", env!("CARGO_PKG_VERSION")),
            [chrome::button("whats-new-open", "What's new", Kind::Button)
                .outline()
                .small()
                .on_click(cx.listener(|app, _, _, cx| app.whats_new_done(true, cx)))
                .into_any_element()],
            chrome::icon_button("whats-new-dismiss", IconName::Close, "Dismiss")
                .on_click(cx.listener(|app, _, _, cx| app.whats_new_done(false, cx))),
            cx,
        )
    }

    /// Applies and saves the look after a change to `prefs.appearance`.
    pub fn set_look(&mut self, cx: &mut Context<Self>) {
        look::apply(self.prefs.appearance.clone(), self.system, cx);
        self.save_prefs();
        cx.notify();
    }

    pub fn go(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        self.commit(cx);
        self.screen = screen;
        self.palette = None;
        self.app_menu = None;
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tour.is_some() {
            return;
        }
        self.commit(cx);
        self.app_menu = None;
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Type an action"));
        self.subscriptions.push(
            cx.subscribe_in(&input, window, |app, _, e: &InputEvent, window, cx| match e {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => {
                    if let Some(id) = app.palette_rows(window, cx).first().map(|d| d.id) {
                        app.run_from_palette(id, window, cx);
                    }
                }
                _ => {}
            }),
        );
        input.update(cx, |s, cx| s.focus(window, cx));
        self.palette = Some(input);
        cx.notify();
    }

    /// The palette's rows now: the actions something handles here, ranked by what was typed.
    pub fn palette_rows(&self, window: &Window, cx: &mut App) -> Vec<&'static actions::ActionDef> {
        let Some(input) = &self.palette else { return Vec::new() };
        let query = input.read(cx).value().to_string();
        let available = actions::available(window, cx);
        crate::palette::rank(&available, &query)
    }

    pub fn run_from_palette(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.palette = None;
        self.focus.focus(window, cx);
        cx.notify();
        let id = id.to_string();
        // after this update ends, so the action finds the window as it will be (the palette gone)
        window.defer(cx, move |window, cx| {
            actions::run(&id, window, cx);
        });
    }

    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tour.is_some() {
            self.end_tour(window, cx);
        } else if let Some(open) = self.app_menu.take() {
            open.target.focus(window, cx);
            cx.notify();
        } else if self.palette.take().is_some() {
            self.focus.focus(window, cx);
            cx.notify();
        } else if self.screen != Screen::Notes {
            self.go(Screen::Notes, window, cx);
        }
    }

    /// What a later launch or a `gpui-stack://` link handed over: `gpui-stack://open?note=<id>` opens a note; the
    /// rest is ignored (an arriving link never changes anything by itself).
    pub fn arrived(&mut self, args: &[String], window: &mut Window, cx: &mut Context<Self>) {
        for arg in args {
            let prefix = format!("{}://open?note=", crate::install::SCHEME);
            if let Some(id) = arg.strip_prefix(&prefix).and_then(|n| n.parse().ok()) {
                self.screen = Screen::Notes;
                self.select(Some(id), window, cx);
            }
        }
        window.activate_window();
    }

    /// The first-run welcome is up: it wasn't put away yet.
    #[must_use]
    pub fn welcome_shown(&self) -> bool {
        !self.prefs.welcomed
    }

    /// The welcome's **Start** or **Take the tour**: either way it shows no more.
    pub fn welcome_done(&mut self, cx: &mut Context<Self>) {
        self.prefs.welcomed = true;
        self.save_prefs();
        cx.notify();
    }

    /// The first-time hint drawn now: the screen's own, not put away yet, never during a tour or under the welcome.
    #[must_use]
    pub fn hint_shown(&self) -> Option<&'static crate::hints::Hint> {
        if self.tour.is_some() || self.welcome_shown() {
            return None;
        }
        crate::hints::for_screen(&self.screen).filter(|h| !self.prefs.hints_seen.iter().any(|s| s == h.id))
    }

    /// A hint's **Got it**: it shows no more.
    pub fn hint_seen(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.prefs.hints_seen.iter().any(|s| s == id) {
            self.prefs.hints_seen.push(id.to_string());
            self.save_prefs();
        }
        cx.notify();
    }

    /// Settings › About's **Show tips again**: every first-time hint shows again on its screen.
    pub fn show_tips_again(&mut self, cx: &mut Context<Self>) {
        self.prefs.hints_seen.clear();
        self.save_prefs();
        cx.notify();
    }

    /// Show me on the screen as it stands: rings the control named `id` for `RING_FOR`, or until a click or a key.
    pub fn ring_control(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.ring = Some(Ring {
            id,
            until: now + showme::RING_FOR,
        });
        self.ring_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(showme::RING_FOR).await;
            let _ = this.update(cx, |app, cx| {
                app.ring = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// What the ring found this frame: a click came (it goes), or the control isn't drawn. A tour's ring stays through
    /// clicks (the scrim takes them), and its card says when the control isn't drawn.
    fn ring_seen(&mut self, seen: Seen, cx: &mut Context<Self>) {
        if let Some(t) = &mut self.tour {
            if seen == Seen::Missing {
                t.missing = true;
                self.ring = None;
            } else {
                return;
            }
        } else {
            // ponytail: a hint's control is always on its screen, so a miss outside a tour just drops the ring;
            // say `showme::NOT_ON_SCREEN` in a notice once a hint can point somewhere it isn't
            self.ring = None;
        }
        cx.notify();
    }

    /// Any key takes a hint's ring away once it is on screen (the key that pressed Show me mustn't).
    fn key_seen(&mut self, cx: &mut Context<Self>) {
        if self.tour.is_none() && self.ring.is_some() && showme::with_anchors(|a| a.ring.is_some()) {
            self.ring = None;
            cx.notify();
        }
    }

    /// Starts the tour from where the window stands (`app.tour`, the welcome's **Take the tour**); not over another.
    pub fn start_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tour.is_some() {
            return;
        }
        self.commit(cx);
        self.palette = None;
        self.app_menu = None;
        self.tour = Some(Touring {
            steps: crate::tours::steps_for(crate::app_menu::shown()),
            at: 0,
            start: self.screen,
            back: window.focused(cx),
            focus: cx.focus_handle(),
            missing: false,
        });
        self.tour_step(0, window, cx);
    }

    /// Shows the tour's step `at`: its place, its control ringed until the tour moves on, the card holding the keys.
    fn tour_step(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(step) = self.tour.as_ref().and_then(|t| t.steps.get(at).copied()) else {
            return;
        };
        if self.screen != step.place.screen()
            && !(step.place == Place::Settings && matches!(self.screen, Screen::Settings(_)))
        {
            self.go(step.place.screen(), window, cx);
        }
        // the last step's ring and card are the next frame's guess no more
        cx.set_global(TourDrawn::default());
        self.ring_timer = None;
        self.ring = Some(Ring {
            id: step.anchor,
            // the tour's ring stays until the tour moves on
            until: cx.background_executor().now() + Duration::from_hours(24),
        });
        if let Some(t) = &mut self.tour {
            t.at = at;
            t.missing = false;
            t.focus.focus(window, cx);
        }
        cx.notify();
    }

    /// The tour's next step (Next, Right or Enter); Done on the last ends it.
    pub fn tour_next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(t) = &self.tour else { return };
        if t.last() {
            self.end_tour(window, cx);
        } else {
            let at = t.at + 1;
            self.tour_step(at, window, cx);
        }
    }

    /// The tour's step before (Back or Left); nothing on the first.
    pub fn tour_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(at) = self.tour.as_ref().and_then(|t| t.at.checked_sub(1)) {
            self.tour_step(at, window, cx);
        }
    }

    /// Ends the tour (Done, Skip tour, Esc): back to the screen it began on, the keyboard where it was. Nothing saved.
    pub fn end_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(t) = self.tour.take() else { return };
        self.ring = None;
        cx.set_global(TourDrawn::default());
        if self.screen != t.start {
            self.go(t.start, window, cx);
        }
        t.back.unwrap_or_else(|| self.focus.clone()).focus(window, cx);
        cx.notify();
    }

    /// Opens the ☰ menu (`app.menu`: its button, or F10) for what has the keyboard now, or closes it. Not during a
    /// tour, and only where the button is drawn (`app_menu::shown`).
    pub fn toggle_app_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.menu_press) {
            return;
        }
        if let Some(open) = self.app_menu.take() {
            open.target.focus(window, cx);
            cx.notify();
            return;
        }
        if !crate::app_menu::shown() || self.tour.is_some() {
            return;
        }
        self.palette = None;
        let target = window.focused(cx).unwrap_or_else(|| self.focus.clone());
        let menu = crate::app_menu::build(&target, window, cx);
        let dismissed = cx.subscribe_in(&menu, window, |app, _, _: &DismissEvent, _, cx| {
            app.app_menu = None;
            cx.notify();
        });
        Focusable::focus_handle(menu.read(cx), cx).focus(window, cx);
        self.app_menu = Some(crate::app_menu::Open {
            menu,
            target,
            dismissed,
        });
        cx.notify();
    }

    /// The open ☰ menu, above its button at the sidebar's foot.
    fn app_menu_overlay(&self) -> Option<AnyElement> {
        let open = self.app_menu.as_ref()?;
        let placed = match self.menu_at {
            Some(b) => anchored()
                .anchor(gpui_kit::Anchor::BottomLeft)
                .position(point(b.origin.x, b.origin.y - px(4.))),
            None => anchored().position(point(px(8.), px(8.))),
        };
        Some(deferred(placed.snap_to_window_with_margin(px(8.)).child(open.menu.clone())).into_any_element())
    }

    /// The ☰ button at the sidebar's foot, named for Show me.
    fn app_menu_button(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_shrink_0()
            // a press while the menu is open closes it (the menu's own press outside); its click mustn't reopen it
            .capture_any_mouse_down(cx.listener(|app, _: &MouseDownEvent, _, _| {
                app.menu_press = app.app_menu.is_some();
            }))
            .child(showme::anchor(
                crate::app_menu::BUTTON,
                chrome::action_button(crate::app_menu::BUTTON, crate::app_menu::ACTION)
                    .selected(self.app_menu.is_some()),
            ))
            .into_any_element()
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let m = look::current(cx).metrics();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(m.sidebar)
            .h_full()
            .gap_1()
            .p_2()
            .bg(theme.sidebar)
            .border_r_1()
            .border_color(theme.border)
            .child(showme::anchor(
                "nav-notes",
                chrome::nav_row(
                    "nav-notes",
                    IconName::StickyNote,
                    "Notes",
                    self.screen == Screen::Notes,
                    "app.notes",
                    cx,
                ),
            ))
            .child(div().flex_1())
            .child(showme::anchor(
                "nav-settings",
                chrome::nav_row(
                    "nav-settings",
                    IconName::Settings,
                    "Settings",
                    matches!(self.screen, Screen::Settings(_)),
                    "app.settings",
                    cx,
                ),
            ))
            // the guide, on the website: never where you are
            .child(showme::anchor(
                "nav-help",
                chrome::nav_row("nav-help", IconName::CircleQuestionMark, "Help", false, "app.help", cx),
            ))
            // the ☰ menu: none on macOS, whose menu bar holds the same commands
            .when(crate::app_menu::shown(), |d| d.child(self.app_menu_button(cx)))
            .into_any_element()
    }

    fn notes_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().clone();
        let listed = self.listed(cx);
        qa::note(&"search".into(), Kind::Field, Some("notes.search"), "Search notes");
        let rows = listed.iter().map(|n| {
            let id = n.id;
            let title = if n.title.trim().is_empty() {
                "Untitled".to_string()
            } else {
                n.title.clone()
            };
            let eid = gpui_kit::ElementId::from(SharedString::from(format!("note-{id}")));
            qa::note(&eid, Kind::Row, None, &title);
            div()
                .id(eid)
                .px_3()
                .py(look::current(cx).metrics().row_pad_y)
                .cursor_pointer()
                .truncate()
                .hover(|s| s.bg(theme.list_hover))
                .when(self.selected == Some(id), |d| d.bg(theme.list_active))
                .child(title)
                .on_click(cx.listener(move |app, _, window, cx| app.select(Some(id), window, cx)))
                .test_support()
        });
        let list = div()
            .flex()
            .flex_col()
            .w(rems(16.))
            .flex_shrink_0()
            .h_full()
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .p_2()
                    .child(showme::anchor("search", Input::new(&self.search).small())),
            )
            .child(div().id("note-list").flex_1().overflow_y_scroll().children(rows))
            .when(listed.is_empty() && !self.notes.notes.is_empty(), |d| {
                d.child(
                    div()
                        .p_3()
                        .text_color(theme.muted_foreground)
                        .child("No note has those words"),
                )
            });
        let editor = if self.selected.is_some() {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(chrome::toolbar(
                    "Note",
                    None,
                    [
                        showme::anchor("new-note", chrome::action_button("new-note", "notes.new")).into_any_element(),
                        chrome::action_button("undo", "edit.undo")
                            .disabled(!self.undo.can_undo())
                            .into_any_element(),
                        chrome::action_button("redo", "edit.redo")
                            .disabled(!self.undo.can_redo())
                            .into_any_element(),
                        chrome::action_button("delete-note", "notes.delete").into_any_element(),
                    ],
                    cx,
                ))
                .child(div().p_3().child(Input::new(&self.title)))
                .child(div().flex_1().px_3().pb_3().child(Textarea::new(&self.body).h_full()))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .child(chrome::toolbar(
                    "Notes",
                    Some(count(self.notes.notes.len())),
                    [showme::anchor("new-note", chrome::action_button("new-note", "notes.new")).into_any_element()],
                    cx,
                ))
                .child(chrome::empty_state(
                    IconName::StickyNote,
                    "No note open",
                    "Start one with New note, or pick one on the left.",
                    "notes",
                    cx,
                ))
                .into_any_element()
        };
        qa::note(&"title".into(), Kind::Field, None, "Title");
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(list)
            .child(editor)
            .into_any_element()
    }

    /// Show me's ring, if one is up and not timed out: after the screen, so it paints over what it rings.
    fn ring_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let app = cx.weak_entity();
        showme::ring(
            self.ring.filter(|r| r.until > cx.background_executor().now()),
            move |seen, _: &mut Window, cx: &mut App| {
                let _ = app.update(cx, |app, cx| app.ring_seen(seen, cx));
            },
            cx,
        )
    }

    fn palette_overlay(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let input = self.palette.clone()?;
        let rows = self.palette_rows(window, cx);
        let theme = cx.theme().clone();
        let items = rows.into_iter().map(|d| {
            let id = d.id;
            let eid = gpui_kit::ElementId::from(SharedString::from(format!("palette-{id}")));
            qa::note(&eid, Kind::Row, Some(id), d.label);
            let keys = actions::keys_now(d, window);
            div()
                .id(eid)
                .flex()
                .gap_2()
                .px_3()
                .py_1()
                .cursor_pointer()
                .hover(|s| s.bg(theme.list_hover))
                .child(div().flex_1().child(d.label))
                .child(div().text_color(theme.muted_foreground).child(keys))
                .on_click(cx.listener(move |app, _, window, cx| app.run_from_palette(id, window, cx)))
                .test_support()
        });
        Some(
            div()
                .absolute()
                .size_full()
                .flex()
                .justify_center()
                .pt(rems(4.))
                .child(
                    div()
                        .id("palette")
                        .w(rems(32.))
                        .max_h(rems(24.))
                        .flex()
                        .flex_col()
                        .bg(theme.popover)
                        .text_color(theme.popover_foreground)
                        .border_1()
                        .border_color(theme.border)
                        .rounded(theme.radius_lg)
                        .shadow_lg()
                        .child(div().p_2().child(Input::new(&input)))
                        .child(div().id("palette-rows").overflow_y_scroll().pb_2().children(items)),
                )
                .into_any_element(),
        )
    }
}

impl Focusable for GpuiStackApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for GpuiStackApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        qa::begin_frame(qa::screen_name(&self.screen));
        self.menu_at = showme::clear(crate::app_menu::BUTTON);
        let theme = cx.theme().clone();
        let content = match self.screen {
            Screen::Notes => self.notes_screen(cx),
            Screen::Settings(page) => crate::settings::render(self, page, window, cx),
        };
        let palette = self.palette_overlay(window, cx);
        let notice = if self.welcome_shown() {
            Some(crate::welcome::card(self, window, cx))
        } else {
            self.hint_shown().map(|h| crate::hints::bar(h, window, cx))
        };
        let ring = self.ring_overlay(cx);
        let tour = crate::tour_view::overlay(self, window, cx);
        let menu = self.app_menu_overlay();
        div()
            .id("root")
            .key_context(WORKSPACE)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .bg(theme.background)
            .text_color(theme.foreground)
            .on_action(cx.listener(|_, _: &Quit, _, cx| cx.quit()))
            .on_action(cx.listener(|app, _: &NewNote, window, cx| app.new_note(window, cx)))
            .on_action(cx.listener(|app, _: &DeleteNote, window, cx| app.delete_note(window, cx)))
            .on_action(cx.listener(|app, _: &FocusSearch, window, cx| {
                app.go(Screen::Notes, window, cx);
                app.search.update(cx, |s, cx| s.focus(window, cx));
            }))
            .on_action(cx.listener(|app, _: &Undo, window, cx| app.undo(window, cx)))
            .on_action(cx.listener(|app, _: &Redo, window, cx| app.redo(window, cx)))
            .on_action(cx.listener(|app, _: &GoNotes, window, cx| app.go(Screen::Notes, window, cx)))
            .on_action(cx.listener(|app, _: &OpenSettings, window, cx| {
                app.go(Screen::Settings(SettingsPage::Appearance), window, cx);
            }))
            .on_action(cx.listener(|app, _: &OpenAbout, window, cx| {
                app.go(Screen::Settings(SettingsPage::About), window, cx);
            }))
            .on_action(cx.listener(|_, _: &Help, _, cx| {
                crate::site::open("index", cx);
            }))
            .on_action(cx.listener(|app, _: &Palette, window, cx| app.open_palette(window, cx)))
            .on_action(cx.listener(|app, _: &Back, window, cx| app.back(window, cx)))
            .on_action(cx.listener(|app, _: &TakeTour, window, cx| app.start_tour(window, cx)))
            .on_action(cx.listener(|app, _: &ShowTips, _, cx| app.show_tips_again(cx)))
            .when(crate::app_menu::shown(), |root| {
                root.on_action(cx.listener(|app, _: &AppMenu, window, cx| app.toggle_app_menu(window, cx)))
            })
            .capture_key_down(cx.listener(|app, _: &KeyDownEvent, _, cx| app.key_seen(cx)))
            .on_action(cx.listener(|app, _: &ZoomIn, _, cx| {
                let z = app.prefs.appearance.zoom.zoomed_in();
                app.set_zoom(z, cx);
            }))
            .on_action(cx.listener(|app, _: &ZoomOut, _, cx| {
                let z = app.prefs.appearance.zoom.zoomed_out();
                app.set_zoom(z, cx);
            }))
            .on_action(cx.listener(|app, _: &ZoomReset, _, cx| app.set_zoom(Zoom::default(), cx)))
            .on_action(cx.listener(|app, _: &gpui_kit::component::input::Escape, window, cx| app.back(window, cx)))
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .when_some(self.problem.clone(), |d, p| {
                        d.child(
                            div()
                                .px_3()
                                .py_1()
                                .bg(theme.danger)
                                .text_color(theme.danger_foreground)
                                .child(p),
                        )
                    })
                    .children(notice)
                    .when(self.whats_new, |d| d.child(Self::updated_card(cx)))
                    .child(div().flex().flex_col().flex_1().min_h_0().child(content))
                    .when_some(self.toast.clone(), |d, t| d.child(chrome::toast(t, cx))),
            )
            .children(palette)
            .child(ring)
            .children(tour)
            .children(menu)
            .min_w(px(640.))
    }
}

/// "1 note", "3 notes": the Notes toolbar's count.
fn count(n: usize) -> SharedString {
    if n == 1 {
        "1 note".into()
    } else {
        format!("{n} notes").into()
    }
}

/// The app's key bindings and app-level handlers, in the library so the tests bind exactly what `main` does.
pub fn bind_keys(cx: &mut App) {
    actions::learn_field_keys(cx);
    let keys = actions::bindings(cx);
    cx.bind_keys(keys);
    cx.on_action(|_: &Quit, cx| cx.quit());
}

/// The window's options: its title, a size that fits every toolbar.
#[must_use]
pub fn window_options() -> gpui_kit::WindowOptions {
    gpui_kit::WindowOptions {
        titlebar: Some(gpui_kit::TitlebarOptions {
            title: Some(TITLE.into()),
            ..Default::default()
        }),
        window_min_size: Some(gpui_kit::size(px(640.), px(400.))),
        app_id: Some(crate::install::APP_ID.into()),
        ..Default::default()
    }
}

/// Opens the window around a new app.
pub fn open(env: &Env, cx: &mut App) -> Option<(gpui_kit::AnyWindowHandle, Entity<GpuiStackApp>)> {
    let opened = gpui_kit::open_window(window_options(), cx, |window, cx| {
        let app = cx.new(|cx| GpuiStackApp::new(env, window, cx));
        let focus = app.read(cx).focus.clone();
        focus.focus(window, cx);
        app
    });
    opened.ok()
}

/// Feeds what later launches hand over (`instance`) into the app, on the UI thread.
pub fn follow_socket(
    rx: async_channel::Receiver<Vec<String>>,
    window: gpui_kit::AnyWindowHandle,
    app: Entity<GpuiStackApp>,
    cx: &mut App,
) {
    cx.spawn(async move |cx| {
        while let Ok(args) = rx.recv().await {
            let _ = cx.update_window(window, |_, window, cx| {
                app.update(cx, |app, cx| app.arrived(&args, window, cx));
            });
        }
    })
    .detach();
}
