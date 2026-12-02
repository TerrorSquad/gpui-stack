//! The appearance settings (theme, accent, text size, density, zoom), the sizes and colours they give, and applying
//! them to the window. The neutral palette lives in `assets/theme.json`; the accent and the text size are set over
//! it, so ten accents need no ten theme files. View code takes colours from `cx.theme()` and sizes from `Metrics`
//! or rems: no hex literals outside this file.

// colours are written as their #rrggbb
#![allow(clippy::unreadable_literal)]

use gpui_kit::component::{Theme, ThemeConfig, ThemeMode, ThemeSet};
use gpui_kit::{App, Hsla, Pixels, Rgba, WindowAppearance, px, rgb};
use serde::{Deserialize, Serialize};
use std::rc::Rc;

pub mod contrast;

pub const THEME_FILE: &str = include_str!("../assets/theme.json");
pub const LIGHT: &str = "GPUI Stack Light";
pub const DARK: &str = "GPUI Stack Dark";

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Blue,
    Teal,
    Green,
    Amber,
    Orange,
    Red,
    Pink,
    Purple,
    Slate,
    Graphite,
}

impl Accent {
    /// libadwaita's nine, then Graphite for no colour at all.
    pub const ALL: [Accent; 10] = [
        Accent::Blue,
        Accent::Teal,
        Accent::Green,
        Accent::Amber,
        Accent::Orange,
        Accent::Red,
        Accent::Pink,
        Accent::Purple,
        Accent::Slate,
        Accent::Graphite,
    ];

    /// The word `prefs.json` holds, and the swatch's id.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Accent::Blue => "blue",
            Accent::Teal => "teal",
            Accent::Green => "green",
            Accent::Amber => "amber",
            Accent::Orange => "orange",
            Accent::Red => "red",
            Accent::Pink => "pink",
            Accent::Purple => "purple",
            Accent::Slate => "slate",
            Accent::Graphite => "graphite",
        }
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TextSize {
    Small,
    #[default]
    Default,
    Large,
    Larger,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
}

/// The `appearance` object in `prefs.json`.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    pub theme: ThemePref,
    pub accent: Accent,
    pub text_size: TextSize,
    pub density: Density,
    /// The whole window's zoom, on top of the text size (`app.zoom_in` and its kin).
    pub zoom: Zoom,
}

/// The window's zoom in whole percent, 50 to 200 in steps of 10. Saved as a factor (`1.1`); a value that is missing,
/// not a number or out of range reads as 100 %.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Zoom(u16);

impl Zoom {
    pub const MIN: u16 = 50;
    pub const MAX: u16 = 200;
    const STEP: u16 = 10;

    /// The zoom at `percent`, rounded to a step and held in range.
    #[must_use]
    pub fn percent(percent: u16) -> Self {
        let stepped = (percent + Self::STEP / 2) / Self::STEP * Self::STEP;
        Self(stepped.clamp(Self::MIN, Self::MAX))
    }

    #[must_use]
    pub fn get(self) -> u16 {
        self.0
    }

    #[must_use]
    pub fn factor(self) -> f32 {
        f32::from(self.0) / 100.
    }

    /// The zoom drawn in a window `width` px wide, with `base` the rem at 100 %. Zooming in never makes the rem
    /// bigger than Larger text's in the smallest window (17 px at 1024 px), scaled to this width, so no toolbar is pushed off screen; a window that narrow already, or a zoom out,
    /// is drawn as asked. A wider window gives the zoom back.
    #[must_use]
    pub fn fitted(self, base: f32, width: f32) -> Self {
        if self.0 <= 100 || base <= 0. {
            return self;
        }
        let most = (FIT_REM * width / FIT_WIDTH).max(base);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // between 100 and the asked zoom
        let percent = ((most / base * 100.).floor() as u16).clamp(100, self.0);
        Self(percent)
    }

    #[must_use]
    pub fn zoomed_in(self) -> Self {
        Self::percent(self.0 + Self::STEP)
    }

    #[must_use]
    pub fn zoomed_out(self) -> Self {
        Self::percent(self.0.saturating_sub(Self::STEP))
    }
}

/// Larger text's rem in the smallest window: the widest text every toolbar is held to fit.
const FIT_REM: f32 = 17.;
const FIT_WIDTH: f32 = 1024.;

impl Default for Zoom {
    fn default() -> Self {
        Self(100)
    }
}

impl Serialize for Zoom {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(f64::from(self.0) / 100.)
    }
}

impl<'de> Deserialize<'de> for Zoom {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // lenient: anything but a factor in range is the default, never an error that loses the rest of the look
        let value = serde_json::Value::deserialize(d)?;
        let percent = value.as_f64().map(|f| (f * 100.).round()).filter(|p| p.is_finite());
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // checked to be 50..=200 first
        Ok(match percent {
            Some(p) if (f64::from(Self::MIN)..=f64::from(Self::MAX)).contains(&p) => Self::percent(p as u16),
            _ => Self::default(),
        })
    }
}

impl gpui_kit::Global for Look {}

/// Chrome geometry from the density, scaled by the zoom. Text size is the rem and changes none of these.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub nav_row: Pixels,
    pub toolbar: Pixels,
    pub row_pad_y: Pixels,
    pub sidebar: Pixels,
}

impl Look {
    /// The mode to draw in: System is whatever the window reports now.
    #[must_use]
    pub fn mode(&self, system: WindowAppearance) -> ThemeMode {
        match self.theme {
            ThemePref::System => system.into(),
            ThemePref::Light => ThemeMode::Light,
            ThemePref::Dark => ThemeMode::Dark,
        }
    }

    #[must_use]
    pub fn rem(&self) -> Pixels {
        let text: f32 = match self.text_size {
            TextSize::Small => 13.,
            TextSize::Default => 14.,
            TextSize::Large => 15.,
            TextSize::Larger => 17.,
        };
        // zoom scales every rem in the window, text size's included
        px(text * self.zoom.factor())
    }

    #[must_use]
    pub fn metrics(&self) -> Metrics {
        let compact = self.density == Density::Compact;
        let z = self.zoom.factor();
        let pick = |c: f32, comfortable: f32| px((if compact { c } else { comfortable } * z).round());
        Metrics {
            nav_row: pick(28., 32.),
            toolbar: pick(40., 48.),
            row_pad_y: pick(6., 10.),
            sidebar: px((200. * z).round()),
        }
    }
}

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0x000000;
const INK: u32 = 0x18181b;
const PAPER: u32 = 0xececf1;

/// WCAG's bar for normal text: the text on an accent fill (a primary button's label) holds it.
pub const TEXT_CONTRAST: f32 = 4.5;

/// The accent's fill and the colour of text on it, the text at 4.5:1 or better. Light mode takes the accent's hex,
/// darkened until white text holds; dark mode lightens it 12 % toward white (so it holds 3:1 on the dark background),
/// takes whichever of white and ink reads better on it, and lightens further if neither holds yet. Graphite is the
/// theme's own foreground and background, for no colour at all.
#[must_use]
pub fn accent(accent: Accent, mode: ThemeMode) -> (Hsla, Hsla) {
    let dark = mode.is_dark();
    let hex = match accent {
        Accent::Blue => 0x3584e4,
        Accent::Teal => 0x2190a4,
        Accent::Green => 0x3a944a,
        Accent::Amber => 0xc88800,
        Accent::Orange => 0xed5b00,
        Accent::Red => 0xe62d42,
        Accent::Pink => 0xd56199,
        Accent::Purple => 0x9141ac,
        Accent::Slate => 0x6f8396,
        Accent::Graphite if dark => return (rgb(PAPER).into(), rgb(INK).into()),
        Accent::Graphite => return (rgb(INK).into(), rgb(WHITE).into()),
    };
    let (white, ink) = (rgb(WHITE), rgb(INK));
    let mut fill = rgb(hex);
    // in 2 % steps; the last step (pure white or black) always holds, so the loop always returns
    for step in 0..=50u8 {
        let t = f32::from(step) * 0.02;
        if dark {
            fill = mix(rgb(hex), rgb(WHITE), (0.12 + t).min(1.));
            let on = if contrast(white, fill) >= contrast(ink, fill) {
                white
            } else {
                ink
            };
            if contrast(on, fill) >= TEXT_CONTRAST {
                return (fill.into(), on.into());
            }
        } else {
            fill = mix(rgb(hex), rgb(BLACK), t);
            if contrast(white, fill) >= TEXT_CONTRAST {
                return (fill.into(), white.into());
            }
        }
    }
    (fill.into(), if dark { ink } else { white }.into())
}

/// The accent's four colours as the theme takes them: the fill, its hover and pressed steps (12 % and 20 % toward
/// the text on it), and that text.
#[must_use]
pub fn accent_steps(look: &Look, mode: ThemeMode) -> [Hsla; 4] {
    let (fill, on) = accent(look.accent, mode);
    let hover = mix(fill.to_rgb(), on.to_rgb(), 0.12).into();
    let active = mix(fill.to_rgb(), on.to_rgb(), 0.2).into();
    [fill, hover, active, on]
}

/// WCAG's contrast ratio between two colours (1 to 21).
#[must_use]
pub fn contrast(a: Rgba, b: Rgba) -> f32 {
    let luminance = |c: Rgba| {
        let lin = |v: f32| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `a` moved `t` of the way to `b`, in sRGB.
fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.,
    }
}

// The viewer is a darkroom whatever the theme: these never follow it.
/// `#0e0e10`
/// The look in force: the global, or the default when nothing set one (a view built bare in a test).
#[must_use]
pub fn current(cx: &App) -> Look {
    cx.try_global::<Look>().cloned().unwrap_or_default()
}

/// The app's two themes from `assets/theme.json`, parsed once per app.
struct Own(Rc<ThemeConfig>, Rc<ThemeConfig>);

impl gpui_kit::Global for Own {}

fn own(cx: &mut App) -> Option<(Rc<ThemeConfig>, Rc<ThemeConfig>)> {
    if let Some(Own(light, dark)) = cx.try_global::<Own>() {
        return Some((light.clone(), dark.clone()));
    }
    // a file that doesn't parse fails `theme_json_parses`, so it never ships
    let set: ThemeSet = serde_json::from_str(THEME_FILE).ok()?;
    let named = |name: &str| set.themes.iter().find(|t| t.name == name).cloned().map(Rc::new);
    let (light, dark) = (named(LIGHT)?, named(DARK)?);
    cx.set_global(Own(light.clone(), dark.clone()));
    Some((light, dark))
}

/// Applies `look` to the window: the theme file's mode, then the accent, text size and radii over it.
///
/// Not through `ThemeRegistry`: every change to the registry makes gpui-kit reload the mode's theme on the next
/// effect flush, which would wipe the accent and text size set here.
pub fn apply(look: Look, system: WindowAppearance, cx: &mut App) {
    if let Some((light, dark)) = own(cx) {
        let theme = Theme::global_mut(cx);
        theme.light_theme = light;
        theme.dark_theme = dark;
    }
    let mode = look.mode(system);
    Theme::change(mode, None, cx);
    // gpui-kit's order: the mode switch loads the theme file's colours, so the accent goes on after it
    let [fill, hover, active, on] = accent_steps(&look, mode);
    Theme::update(cx, |t| {
        (t.primary, t.primary_hover, t.primary_active, t.primary_foreground) = (fill, hover, active, on);
        (
            t.button_primary,
            t.button_primary_hover,
            t.button_primary_active,
            t.button_primary_foreground,
        ) = (fill, hover, active, on);
        (t.sidebar_primary, t.sidebar_primary_foreground) = (fill, on);
        (t.link, t.link_hover, t.link_active) = (fill, hover, active);
        (t.ring, t.caret) = (fill, fill);
        t.selection = fill.opacity(0.3);
        // gpui-kit's focus ring is the ring colour at a fraction of its opacity, under 3:1 on the backgrounds
        // (WCAG 1.4.11); off, its controls draw a 1 px line in the full ring colour
        t.focus_ring = false;
        t.font_size = look.rem();
        t.radius = px(6.);
        t.radius_lg = px(10.);
    });
    cx.set_global(look);
}
