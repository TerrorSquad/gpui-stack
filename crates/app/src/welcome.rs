//! The first-run welcome: a card in the notice slot (never a modal, so it blocks no click) with the defaults as they
//! stand, each changeable here or in Settings, a line naming the palette's key as bound now, then **Take the tour**
//! and **Start**. Either puts it away for good (`prefs.json` `welcomed`). Nothing on it changes a note.

use crate::app::{GpuiStackApp, Screen, SettingsPage};
use crate::chrome;
use crate::look::ThemePref;
use crate::qa::Kind;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, relative, rems,
};

/// The welcome's lead: the rows under it are the defaults as they stand.
pub const DEFAULTS: &str = "These are the defaults. Change any now, or later in Settings.";
/// The palette's line, its key as bound now.
pub const PALETTE: &str = "Press {key:app.palette} to find any action by name.";

/// One row: its label, a muted line under it, the control on the right.
fn row(label: &'static str, line: &'static str, control: impl IntoElement, cx: &Context<GpuiStackApp>) -> AnyElement {
    let theme = cx.theme();
    div()
        .flex()
        .items_center()
        .gap_3()
        .py_1()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(label)
                .child(div().text_sm().text_color(theme.muted_foreground).child(line)),
        )
        .child(div().flex_none().flex().gap_1().child(control))
        .into_any_element()
}

pub fn card(app: &GpuiStackApp, window: &Window, cx: &mut Context<GpuiStackApp>) -> AnyElement {
    let theme_now = app.prefs.appearance.theme;
    let modes = [
        ("welcome-theme-system", "System", ThemePref::System),
        ("welcome-theme-light", "Light", ThemePref::Light),
        ("welcome-theme-dark", "Dark", ThemePref::Dark),
    ]
    .map(|(id, label, pref)| {
        chrome::choice(id, label, theme_now == pref).on_click(cx.listener(move |app, _, _, cx| {
            app.prefs.appearance.theme = pref;
            app.set_look(cx);
        }))
    });
    let rows = [
        row(
            "Light or dark",
            "System follows your computer's appearance.",
            div().flex().gap_1().children(modes),
            cx,
        ),
        row(
            "Accent and text size",
            "Settings › Appearance holds them, and the zoom.",
            chrome::button("welcome-appearance", "Open Settings", Kind::Navigates)
                .outline()
                .small()
                .on_click(cx.listener(|app, _, window, cx| {
                    app.go(Screen::Settings(SettingsPage::Appearance), window, cx);
                })),
            cx,
        ),
    ];
    let palette = crate::actions::fill_keys_plain(PALETTE, |id| crate::actions::keys_for(id, window));
    let theme = cx.theme();
    div()
        .id("welcome")
        .flex()
        .flex_shrink_0()
        // a short window keeps most of its height for the screen: the rows scroll instead, Start always in sight
        .max_h(relative(0.5))
        .gap_3()
        .px_4()
        .py_3()
        .bg(theme.muted)
        .border_b_1()
        .border_color(theme.border)
        .child(Icon::from(IconName::BookOpen).text_color(theme.muted_foreground))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .id("welcome-body")
                        .min_h_0()
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("Welcome to {}", gpui_stack_core::APP_NAME)),
                        )
                        .child(div().text_sm().child(DEFAULTS))
                        .child(div().max_w(rems(36.)).flex().flex_col().children(rows))
                        .child(div().text_sm().child(palette)),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            chrome::button("welcome-tour", "Take the tour", Kind::Button)
                                .outline()
                                .small()
                                .on_click(cx.listener(|app, _, window, cx| {
                                    app.welcome_done(cx);
                                    app.start_tour(window, cx);
                                })),
                        )
                        .child(
                            chrome::button("welcome-start", "Start", Kind::Button)
                                .primary()
                                .small()
                                .on_click(cx.listener(|app, _, _, cx| app.welcome_done(cx))),
                        ),
                ),
        )
        .test_support()
        .into_any_element()
}
