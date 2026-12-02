//! Pieces every screen shares, so a style lives in one place. Every clickable control is made here (or calls
//! `qa::note` itself), so the control registry lists it and it has an accessible name.

use crate::look;
use crate::qa::{self, Kind};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, div, rems,
};

/// The Title role: section and panel titles.
pub fn section_title(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(rems(1.125))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// A screen's top row at the density's height: the title, then the actions on the right. A long title gives way
/// first (to an ellipsis), so the actions always stay in the window.
pub fn toolbar(title: impl Into<SharedString>, actions: impl IntoIterator<Item = AnyElement>, cx: &App) -> Div {
    let theme = cx.theme();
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
        .child(div().flex_1())
        .children(actions)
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

/// What an empty screen says: an icon, a title and the one next step.
pub fn empty_state(icon: impl Into<Icon>, title: &str, body: &str, cx: &App) -> AnyElement {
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
