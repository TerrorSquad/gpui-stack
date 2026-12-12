//! Pieces every screen shares, so a style lives in one place. Every clickable control is made here (or calls
//! `qa::note` itself), so the control registry lists it and it has an accessible name.

use crate::look;
use crate::qa::{self, Kind};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, div, px, rems,
};

/// The Title role: section and panel titles.
pub fn section_title(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(rems(1.125))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// A screen's top row at the density's height: the title, its muted count (`meta`), then the actions on the right.
///
/// Short of room the count gives way first, whole (never cut mid-word, `toolbar_count_whole_or_gone`), then the
/// title (to an ellipsis), so the actions always stay in the window.
pub fn toolbar(
    title: impl Into<SharedString>,
    meta: Option<SharedString>,
    actions: impl IntoIterator<Item = AnyElement>,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let meta = meta.map(|meta| {
        // short of room the text wraps to a second line, under the bar's height and clipped, behind a first line
        // held open by a bar-high strut of no width: whole or not at all
        let text = div()
            .id("toolbar-meta-text")
            .flex_shrink_0()
            .whitespace_nowrap()
            .child(meta)
            .test_support();
        let mut count = div()
            .id("toolbar-meta")
            .min_w_0()
            .h_full()
            .flex()
            .flex_wrap()
            .items_center()
            .content_start()
            .overflow_hidden()
            .text_size(rems(0.875))
            .text_color(theme.muted_foreground)
            .child(div().h_full())
            .child(text);
        // it shrinks first and hardest
        count.style().flex_shrink = Some(1000.);
        count.test_support()
    });
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .h(look::current(cx).metrics().toolbar)
        .px_3()
        .border_b_1()
        .border_color(theme.border)
        .child(section_title(title).min_w_0().truncate())
        .children(meta)
        .child(div().flex_1())
        .children(actions)
}

/// The muted Meta role: hints and secondary lines.
pub fn meta(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(rems(0.875))
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

/// A key drawn as a key: a cap with a field's edge, at body size. `key` is as the platform writes it
/// (`Kbd::format`, `actions::keys_now`).
pub fn keycap(key: impl Into<SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h(rems(1.5))
        .min_w(rems(2.))
        .px_1p5()
        .rounded(px(4.))
        .border_1()
        .border_b_2()
        .border_color(theme.input)
        .bg(theme.background)
        .text_size(rems(0.875))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.foreground)
        .whitespace_nowrap()
        .child(key.into())
}

/// A command on a list row (Open, Restore, Show again…): a small outline button with its label, the one treatment
/// every row's actions share, so none reads as a plain label. A row's command is never primary: primary is a decision
/// area's default, the one Enter runs.
#[must_use]
pub fn row_action(id: impl Into<ElementId>, label: &'static str) -> Button {
    button(id, label, Kind::Button).small().outline()
}

/// The small `?` beside a tricky control, opening its guide page (`site::GUIDE`); named "Guide: <page>", its id
/// `help-<name>` (named for its place: two on one screen may open one page).
#[must_use]
pub fn help_link(name: &str, page: &'static str) -> Button {
    debug_assert!(crate::site::url(page).is_some(), "no guide page {page}");
    let words = page.replace('-', " ");
    let label = format!("Guide: {}{}", words[..1].to_uppercase(), &words[1..]);
    let id = ElementId::from(SharedString::from(format!("help-{name}")));
    qa::note(&id, Kind::Button, None, &label);
    Button::new(id)
        .icon(gpui_kit::assets::IconName::CircleQuestionMark)
        .ghost()
        .xsmall()
        .tooltip(label.clone())
        .accessibility_label(label)
        .on_click(move |_, _, cx| {
            crate::site::open(page, cx);
        })
}

/// A section title with its `?` beside it.
#[must_use]
pub fn section_title_help(title: &'static str, page: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(section_title(title))
        .child(help_link(&title.to_lowercase().replace(' ', "-"), page))
}

/// An empty state's quiet link to the guide's page that says more, in the browser.
#[must_use]
pub fn learn_more(page: &'static str) -> Button {
    debug_assert!(crate::site::url(page).is_some(), "no guide page {page}");
    let id = ElementId::from(SharedString::from(format!("learn-{page}")));
    qa::note(&id, Kind::Button, None, "Learn more");
    Button::new(id)
        .label("Learn more")
        .link()
        .accessibility_label("Learn more")
        .on_click(move |_, _, cx| {
            crate::site::open(page, cx);
        })
}

/// Rows grouped in one rounded card on the surface colour, a hairline between them (libadwaita's boxed list).
pub fn boxed_list(title: Option<Div>, rows: impl IntoIterator<Item = AnyElement>, cx: &App) -> Div {
    let theme = cx.theme();
    let card = div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(theme.border)
        .bg(theme.secondary)
        .children(rows.into_iter().enumerate().map(|(i, row)| {
            div()
                .when(i > 0, |d| d.border_t_1().border_color(theme.border))
                .child(row)
        }));
    div().flex().flex_col().gap_2().children(title).child(card)
}

/// A boxed list's row: a label on the left, its control on the right, padded by density.
pub fn list_row(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let pad = look::current(cx).metrics().row_pad_y;
    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .px_4()
        .py(pad)
}

/// The notice: an inline row on the muted colour with an icon, the text, its buttons and a close button.
pub fn banner(
    id: &'static str,
    icon: impl Into<Icon>,
    text: impl Into<SharedString>,
    actions: impl IntoIterator<Item = AnyElement>,
    close: Button,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    div()
        .id(id)
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .bg(theme.muted)
        .border_b_1()
        .border_color(theme.border)
        .child(icon.into().text_color(theme.muted_foreground))
        .child(div().flex_1().child(text.into()))
        .children(actions)
        .child(close.small())
        .into_any_element()
}

/// A card's buttons, right-aligned; the caller puts the primary last.
pub fn button_row(buttons: impl IntoIterator<Item = Button>) -> Div {
    div().flex().flex_wrap().justify_end().gap_2().children(buttons)
}

/// A small ghost button showing only an icon. Its tooltip is also its accessible name, since there is no label.
pub fn icon_button(id: impl Into<ElementId>, icon: impl Into<Icon>, tooltip: &'static str) -> Button {
    let id = id.into();
    qa::note(&id, Kind::Button, None, tooltip);
    Button::new(id)
        .icon(icon.into())
        .ghost()
        .compact()
        .tooltip(tooltip)
        .accessibility_label(tooltip)
}

/// A labelled button the control registry lists.
#[must_use]
pub fn button(id: impl Into<ElementId>, label: &'static str, kind: Kind) -> Button {
    let id = id.into();
    qa::note(&id, kind, None, label);
    Button::new(id).label(label).accessibility_label(label)
}

/// An icon button for a registry action: its icon, accessible name and tooltip come from the table, and the tooltip
/// shows the key bound to it now, so a button never names an action unlike the keys and menus do. Never a literal
/// tooltip for an action.
#[must_use]
pub fn action_button(id: impl Into<ElementId>, action: &'static str) -> Button {
    let def = crate::actions::find(action);
    debug_assert!(def.is_some(), "{action} isn't in the action table");
    let id = id.into();
    qa::note(&id, Kind::Button, Some(action), def.map_or(action, |d| d.label));
    let button = Button::new(id).ghost().compact();
    let Some(def) = def else { return button };
    let dispatch = def.make;
    button
        .when_some(def.icon, Button::icon)
        .tooltip_with_action(def.label, &*(def.make)(), Some(def.context))
        .accessibility_label(def.label)
        .on_click(move |_, window, cx| window.dispatch_action(dispatch(), cx))
}

/// One of several choices (a theme, an accent): selected when it is the one in force.
#[must_use]
pub fn choice(id: impl Into<ElementId>, label: &'static str, on: bool) -> Button {
    let id = id.into();
    qa::note(&id, Kind::Toggle, None, label);
    Button::new(id)
        .label(label)
        .small()
        .outline()
        .selected(on)
        .accessibility_label(label)
}

/// A sidebar row that goes somewhere, highlighted when it is where you are.
pub fn nav_row(
    id: &'static str,
    icon: impl Into<Icon>,
    label: &'static str,
    active: bool,
    action: &'static str,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let m = look::current(cx).metrics();
    qa::note(&ElementId::from(id), Kind::Navigates, Some(action), label);
    let dispatch = crate::actions::find(action).map(|d| d.make);
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .h(m.nav_row)
        .px_2()
        .rounded(theme.radius)
        .cursor_pointer()
        .text_color(theme.sidebar_foreground)
        // hover is style-only: a refinement, never per-row state or a notify
        .hover(|s| s.bg(theme.list_hover))
        .when(active, |d| d.bg(theme.list_active))
        .child(icon.into())
        .child(label)
        .on_click(move |_, window, cx| {
            if let Some(make) = dispatch {
                window.dispatch_action(make(), cx);
            }
        })
        // tests find it by its id
        .test_support()
        .into_any_element()
}

/// What an empty screen says: an icon, a title, the one next step, and a Learn more to the guide's `page`.
pub fn empty_state(icon: impl Into<Icon>, title: &str, body: &str, page: &'static str, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_2()
        .child(icon.into().size(rems(2.)).text_color(theme.muted_foreground))
        .child(section_title(title.to_string()))
        .child(div().text_color(theme.muted_foreground).child(body.to_string()))
        .child(learn_more(page))
        .into_any_element()
}

/// What an edit did, in the notice slot, with Undo; the app takes it away.
pub fn toast(words: impl Into<SharedString>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .id("toast")
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_3()
        .px_3()
        .py_1()
        .bg(theme.muted)
        .border_t_1()
        .border_color(theme.border)
        .child(div().flex_1().child(words.into()))
        .child(action_button("toast-undo", "edit.undo").label("Undo").small())
        .into_any_element()
}
