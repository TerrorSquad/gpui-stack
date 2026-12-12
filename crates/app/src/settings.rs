//! Settings: Appearance, Keys (the keys bound now, by group) and About. Each page reads and changes `GpuiStackApp::prefs`; a
//! change applies at once and is saved.

use crate::actions::{self, Group};
use crate::app::{GpuiStackApp, Screen, SettingsPage};
use crate::chrome;
use crate::look::{Accent, TextSize, ThemePref};
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _};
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

pub fn render(app: &GpuiStackApp, page: SettingsPage, window: &Window, cx: &mut Context<GpuiStackApp>) -> AnyElement {
    let tabs = SettingsPage::ALL.map(|p| {
        let id = format!("settings-{}", p.label().to_lowercase());
        chrome::choice(gpui_kit::SharedString::from(id), p.label(), p == page)
            .on_click(cx.listener(move |app, _, window, cx| app.go(Screen::Settings(p), window, cx)))
            .into_any_element()
    });
    let body = match page {
        SettingsPage::Appearance => appearance(app, cx),
        SettingsPage::Keys => keys(window, cx),
        SettingsPage::About => about(app, cx),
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

/// Every action by group, with the keys bound to it now and the id `prefs.json` `keys` names it by.
fn keys(window: &Window, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let groups = Group::ALL.map(|g| {
        let rows = actions::ACTIONS.iter().filter(|d| d.group == g).map(|d| {
            div()
                .flex()
                .gap_3()
                .py_1()
                .child(div().w(rems(12.)).child(d.label))
                .child(div().w(rems(11.)).child(actions::keys_now(d, window)))
                .child(div().text_color(theme.muted_foreground).child(d.id))
        });
        div()
            .pb_3()
            .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(g.title()))
            .children(rows)
    });
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .pb_2()
                .child("To change a key, add it to `keys` in prefs.json by the action's id."),
        )
        .children(groups)
        .into_any_element()
}

fn about(app: &GpuiStackApp, cx: &App) -> AnyElement {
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
        .child(
            div().pt_2().flex().child(
                chrome::button("about-whats-new", "What's new", crate::qa::Kind::Button)
                    .outline()
                    .small()
                    .on_click(|_, _, cx| {
                        crate::site::open(&format!("whats-new#{}", env!("CARGO_PKG_VERSION")), cx);
                    }),
            ),
        )
        // the tips: greyed while none is put away
        .child(
            div().pt_2().flex().child(
                chrome::button("about-show-tips", "Show tips again", crate::qa::Kind::Button)
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(crate::actions::ShowTips), cx))
                    .outline()
                    .small()
                    .disabled(app.prefs.hints_seen.is_empty()),
            ),
        )
        .into_any_element()
}
