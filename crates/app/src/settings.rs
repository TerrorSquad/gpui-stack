//! Settings: Appearance, Keys (the keys bound now, by group) and About. Each page reads and changes `GpuiStackApp::prefs`; a
//! change applies at once and is saved.

use crate::actions::{self, Group};
use crate::app::{GpuiStackApp, Screen, SettingsPage};
use crate::chrome;
use crate::look::{Accent, TextSize, ThemePref};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div,
};
use gpui_kit::{SharedString, rems, uniform_list};
use gpui_stack_core::update;
use std::sync::LazyLock;

/// A boxed list's row: the setting's name on the left, its control on the right.
fn row(id: &'static str, label: &'static str, control: impl IntoElement, cx: &App) -> AnyElement {
    chrome::list_row(id, cx)
        .child(div().flex_shrink_0().child(label))
        .child(control)
        .into_any_element()
}

pub fn render(app: &GpuiStackApp, page: SettingsPage, window: &Window, cx: &mut Context<GpuiStackApp>) -> AnyElement {
    let tabs = SettingsPage::ALL.map(|p| {
        let id = format!("settings-{}", p.label().to_lowercase());
        chrome::choice(gpui_kit::SharedString::from(id), p.label(), p == page)
            .on_click(cx.listener(move |app, _, window, cx| app.go(Screen::Settings(p), window, cx)))
            .into_any_element()
    });
    let body = match page {
        SettingsPage::Appearance => div()
            .flex()
            .flex_col()
            .gap_4()
            .child(appearance(app, cx))
            .child(
                // at the page's foot, greyed while the page is at its defaults
                div().flex().child(
                    chrome::button("settings-reset", "Reset to defaults", crate::qa::Kind::Button)
                        .outline()
                        .small()
                        .disabled(app.prefs.appearance == crate::look::Look::default())
                        .on_click(cx.listener(|app, _, _, cx| app.reset_appearance(cx))),
                ),
            )
            .into_any_element(),
        SettingsPage::Keys => keys(window, cx),
        SettingsPage::About => about(app, cx),
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .child(chrome::toolbar("Settings", None, tabs, cx))
        .child(div().id("settings-body").flex_1().overflow_y_scroll().p_4().child(body))
        .into_any_element()
}

fn appearance(app: &GpuiStackApp, cx: &mut Context<GpuiStackApp>) -> AnyElement {
    let look = &app.prefs.appearance;
    let themes = [
        (ThemePref::System, "System"),
        (ThemePref::Light, "Light"),
        (ThemePref::Dark, "Dark"),
    ]
    .map(|(t, label)| {
        chrome::choice(
            gpui_kit::SharedString::from(format!("theme-{label}")),
            label,
            look.theme == t,
        )
        .on_click(cx.listener(move |app, _, _, cx| {
            app.prefs.appearance.theme = t;
            app.set_look(cx);
        }))
    });
    let accents = Accent::ALL.map(|a| {
        let label = accent_label(a);
        chrome::choice(
            gpui_kit::SharedString::from(format!("accent-{}", a.name())),
            label,
            look.accent == a,
        )
        .on_click(cx.listener(move |app, _, _, cx| {
            app.prefs.appearance.accent = a;
            app.set_look(cx);
        }))
    });
    let sizes = [
        (TextSize::Small, "Small"),
        (TextSize::Default, "Default"),
        (TextSize::Large, "Large"),
        (TextSize::Larger, "Larger"),
    ]
    .map(|(t, label)| {
        chrome::choice(
            gpui_kit::SharedString::from(format!("text-{label}")),
            label,
            look.text_size == t,
        )
        .on_click(cx.listener(move |app, _, _, cx| {
            app.prefs.appearance.text_size = t;
            app.set_look(cx);
        }))
    });
    let zoom = format!("{} %", look.zoom.get());
    chrome::boxed_list(
        Some(chrome::section_title_help("Appearance", "appearance")),
        [
            row("row-theme", "Theme", div().flex().gap_1().children(themes), cx),
            row(
                "row-accent",
                "Accent",
                div().flex().flex_wrap().justify_end().gap_1().children(accents),
                cx,
            ),
            row("row-text-size", "Text size", div().flex().gap_1().children(sizes), cx),
            row("row-zoom", "Zoom", zoom, cx),
        ],
        cx,
    )
    .into_any_element()
}

fn accent_label(a: Accent) -> &'static str {
    match a {
        Accent::Blue => "Blue",
        Accent::Teal => "Teal",
        Accent::Green => "Green",
        Accent::Amber => "Amber",
        Accent::Orange => "Orange",
        Accent::Red => "Red",
        Accent::Pink => "Pink",
        Accent::Purple => "Purple",
        Accent::Slate => "Slate",
        Accent::Graphite => "Graphite",
    }
}

/// Every action by group, with the keys bound to it now and the id `prefs.json` `keys` names it by.
fn keys(window: &Window, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let groups = Group::ALL.map(|g| {
        let rows = actions::ACTIONS.iter().filter(|d| d.group == g).map(|d| {
            let now = actions::keys_now(d, window);
            let caps = now.split_whitespace().map(|k| chrome::keycap(k.to_string(), cx));
            chrome::list_row(gpui_kit::SharedString::from(format!("key-{}", d.id)), cx)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(d.label)
                        .child(div().text_sm().text_color(theme.muted_foreground).child(d.id)),
                )
                .child(div().flex().gap_1().children(caps))
                .into_any_element()
        });
        chrome::boxed_list(Some(chrome::section_title(g.title())), rows, cx)
    });
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(chrome::meta(
                    "To change a key, add it to `keys` in prefs.json by the action's id.",
                    cx,
                ))
                .child(chrome::help_link("keys", "keyboard")),
        )
        .children(groups)
        .into_any_element()
}

/// The commit this build was made from (`GPUI_STACK_BUILD_COMMIT`, set by the release builds), or "local build".
#[must_use]
pub fn build() -> &'static str {
    option_env!("GPUI_STACK_BUILD_COMMIT")
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .unwrap_or("local build")
}

/// The crates the app is built with and their licences (`mise run licences`; `third_party_lists_every_crate`).
pub const THIRD_PARTY: &str = include_str!("../assets/third-party.txt");

/// The widest line of the third-party list, in characters; a longer one is broken at a space.
const LINE: usize = 100;

/// `text`'s lines, each longer one broken at spaces (or, with none, by characters) into lines of at most `LINE`.
#[must_use]
pub fn wrap(text: &str) -> Vec<SharedString> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim_end();
        while rest.chars().count() > LINE {
            let cut = rest.char_indices().nth(LINE).map_or(rest.len(), |(i, _)| i);
            let at = rest[..cut].rfind(' ').filter(|&i| i > 0).unwrap_or(cut);
            out.push(SharedString::from(rest[..at].to_string()));
            rest = rest[at..].trim_start();
        }
        out.push(SharedString::from(rest.to_string()));
    }
    out
}

/// The third-party list, made once, in a scrolling box under About's rows.
fn third_party(cx: &App) -> AnyElement {
    static LINES: LazyLock<Vec<SharedString>> = LazyLock::new(|| wrap(THIRD_PARTY));
    let theme = cx.theme();
    let lines: &'static [SharedString] = &LINES;
    div()
        .id("third-party")
        .h(rems(24.))
        .flex()
        .flex_col()
        .p_2()
        .rounded(theme.radius)
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .child(
            uniform_list("third-party-lines", lines.len(), move |range, _, _: &mut App| {
                range
                    .map(|i| {
                        div()
                            .font_family("monospace")
                            .text_size(rems(0.8125))
                            .whitespace_nowrap()
                            .child(lines[i].clone())
                    })
                    .collect::<Vec<_>>()
            })
            .flex_1()
            .min_h_0(),
        )
        .into_any_element()
}

fn about(app: &GpuiStackApp, cx: &mut Context<GpuiStackApp>) -> AnyElement {
    let check = if update::ENABLED {
        "Checks for a newer version once a day, when turned on."
    } else {
        "This build doesn't check for updates."
    };
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(chrome::section_title(gpui_stack_core::APP_NAME))
                .child(format!("Version {}", env!("CARGO_PKG_VERSION")))
                .child(chrome::meta(format!("Build: {}", build()), cx))
                .child(chrome::meta(format!("Licence: {}", env!("CARGO_PKG_LICENSE")), cx))
                .child(chrome::meta(check, cx)),
        )
        .child(chrome::boxed_list(
            None,
            [
                row(
                    "row-whats-new",
                    "What changed in each version",
                    chrome::row_action("about-whats-new", "What's new").on_click(|_, _, cx| {
                        crate::site::open(&format!("whats-new#{}", env!("CARGO_PKG_VERSION")), cx);
                    }),
                    cx,
                ),
                // the tips: greyed while none is put away
                row(
                    "row-show-tips",
                    "First-time tips",
                    chrome::row_action("about-show-tips", "Show tips again")
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::ShowTips), cx))
                        .disabled(app.prefs.hints_seen.is_empty()),
                    cx,
                ),
                row(
                    "row-third-party",
                    "Third-party licences",
                    chrome::row_action(
                        "about-third-party",
                        if app.third_party {
                            "Hide licences"
                        } else {
                            "Show licences"
                        },
                    )
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.third_party = !app.third_party;
                        cx.notify();
                    })),
                    cx,
                ),
            ],
            cx,
        ))
        .when(app.third_party, |d| d.child(third_party(cx)))
        .into_any_element()
}
