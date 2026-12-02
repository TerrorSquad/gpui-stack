//! Settings (Appearance, Keys, About) and the Help screen. Each page reads and changes `GpuiStackApp::prefs`; a
//! change applies at once and is saved.

use crate::actions::{self, Group};
use crate::app::{GpuiStackApp, Screen, SettingsPage};
use crate::chrome;
use crate::help;
use crate::look::{Accent, TextSize, ThemePref};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, rems,
};
use gpui_stack_core::update;

fn row(label: &'static str, control: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .py_2()
        .child(div().w(rems(10.)).child(label))
        .child(control)
        .into_any_element()
}

pub fn render(app: &GpuiStackApp, page: SettingsPage, cx: &mut Context<GpuiStackApp>) -> AnyElement {
    let tabs = SettingsPage::ALL.map(|p| {
        let id = format!("settings-{}", p.label().to_lowercase());
        chrome::choice(gpui_kit::SharedString::from(id), p.label(), p == page)
            .on_click(cx.listener(move |app, _, window, cx| app.go(Screen::Settings(p), window, cx)))
            .into_any_element()
    });
    let body = match page {
        SettingsPage::Appearance => appearance(app, cx),
        SettingsPage::Keys => keys(cx),
        SettingsPage::About => about(cx),
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .child(chrome::toolbar("Settings", tabs, cx))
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
    div()
        .flex()
        .flex_col()
        .child(row("Theme", div().flex().gap_1().children(themes)))
        .child(row("Accent", div().flex().flex_wrap().gap_1().children(accents)))
        .child(row("Text size", div().flex().gap_1().children(sizes)))
        .child(row("Zoom", format!("{} %", look.zoom.get())))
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

fn keys(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let rows = actions::ACTIONS.iter().map(|d| {
        div()
            .flex()
            .gap_3()
            .py_1()
            .child(div().w(rems(12.)).child(d.label))
            .child(div().w(rems(10.)).text_color(theme.muted_foreground).child(d.id))
            .child(div().child(d.keys.join("  ")))
    });
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .pb_2()
                .child("To change a key, add it to `keys` in prefs.json by the action's id."),
        )
        .children(rows)
        .into_any_element()
}

fn about(cx: &App) -> AnyElement {
    let theme = cx.theme();
    let check = if update::ENABLED {
        "Checks for a newer version once a day, when turned on."
    } else {
        "This build doesn't check for updates."
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(chrome::section_title(gpui_stack_core::APP_NAME))
        .child(format!("Version {}", env!("CARGO_PKG_VERSION")))
        .child(
            div()
                .text_color(theme.muted_foreground)
                .child(format!("Licence: {}", env!("CARGO_PKG_LICENSE"))),
        )
        .child(div().text_color(theme.muted_foreground).child(check))
        .into_any_element()
}

/// Help: every topic with its keys filled in, the cheat-sheet from the registry, and what's new.
pub fn help(window: &Window, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let topics = help::TOPICS.iter().map(|t| {
        let body = actions::fill_keys(t.body, |id| actions::keys_for(id, window)).replace("**", "");
        div()
            .flex()
            .flex_col()
            .gap_1()
            .pb_4()
            .child(chrome::section_title(t.title))
            .child(body)
    });
    let cheat = Group::ALL.map(|g| {
        let rows = actions::cheat_rows(g, window)
            .into_iter()
            .map(|(keys, label, description)| {
                div()
                    .flex()
                    .gap_3()
                    .py_1()
                    .child(div().w(rems(8.)).child(keys))
                    .child(div().w(rems(10.)).child(label))
                    .child(div().text_color(theme.muted_foreground).child(description))
            });
        div()
            .pb_3()
            .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(g.title()))
            .children(rows)
    });
    let news = help::WHATS_NEW.iter().map(|(date, lines)| {
        div()
            .pb_2()
            .child(div().text_color(theme.muted_foreground).child(*date))
            .children(lines.iter().map(|l| div().child(*l)))
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .child(chrome::toolbar("Help", [], cx))
        .child(
            div()
                .id("help-body")
                .flex_1()
                .overflow_y_scroll()
                .p_4()
                .children(topics)
                .child(chrome::section_title("Keys"))
                .children(cheat)
                .child(chrome::section_title("What's new"))
                .children(news),
        )
        .into_any_element()
}
