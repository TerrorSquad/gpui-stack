//! First-time hints: one quiet line at the top of a screen the first time it opens, with **Show me** (Show me's ring
//! on the control it names) and **Got it**, which puts it away for good (`prefs.json` `hintsSeen`; Settings › About's
//! **Show tips again** empties it). The table is pure; the bar is drawn in the notice slot, never during a tour or
//! while the welcome is up (`GpuiStackApp::hint_shown`).

use crate::app::{GpuiStackApp, Screen};
use crate::chrome;
use crate::qa::Kind;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, TestSupportExt as _,
    Window, div,
};

/// One screen's hint: its id in `hintsSeen`, the control Show me rings, and its words (`{key:…}` filled with the keys
/// bound now, never a written key).
#[derive(Debug, PartialEq, Eq)]
pub struct Hint {
    pub id: &'static str,
    pub anchor: &'static str,
    pub text: &'static str,
}

pub static HINTS: &[Hint] = &[Hint {
    id: "notes",
    anchor: "new-note",
    text: "A note is saved as you type. {key:notes.new} starts another, and {key:edit.undo} takes back the last \
change.",
}];

/// The hint for `screen`, seen or not.
#[must_use]
pub fn for_screen(screen: &Screen) -> Option<&'static Hint> {
    let id = match screen {
        Screen::Notes => "notes",
        Screen::Settings(_) => return None,
    };
    HINTS.iter().find(|h| h.id == id)
}

/// The hint's bar: its words, **Show me** and **Got it**.
pub fn bar(hint: &'static Hint, window: &Window, cx: &mut Context<GpuiStackApp>) -> AnyElement {
    let theme = cx.theme();
    let text = crate::actions::fill_keys_plain(hint.text, |id| crate::actions::keys_for(id, window));
    div()
        .id("hint")
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .bg(theme.muted)
        .border_b_1()
        .border_color(theme.border)
        .child(Icon::from(IconName::Info).text_color(theme.muted_foreground))
        .child(div().flex_1().min_w_0().text_sm().child(text))
        .child(
            chrome::button("hint-show-me", "Show me", Kind::Button)
                .outline()
                .small()
                .on_click(cx.listener(move |app, _, _, cx| app.ring_control(hint.anchor, cx))),
        )
        .child(
            chrome::button("hint-got-it", "Got it", Kind::Button)
                .ghost()
                .small()
                .on_click(cx.listener(move |app, _, _, cx| app.hint_seen(hint.id, cx))),
        )
        .test_support()
        .into_any_element()
}
