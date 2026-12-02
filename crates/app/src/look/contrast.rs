//! WCAG 2.2 AA contrast over the app's own theme file (docs/adr/0006). Pure: no GPUI, so the maths and the pairs
//! read the same in a unit test as in the window.
//!
//! The pairs are the ones the window draws, not every token on every token: text on the surfaces it sits on at
//! 4.5:1 (1.4.3, normal text), and the marks and edges a control is known by at 3:1 (1.4.11). The accent's own
//! tokens (`primary`, `link`, `ring`, ...) are replaced by `look::apply` from the chosen accent, whose maths holds
//! them (`accent_contrast`); plain borders and dividers only group things and carry no meaning, so they are left out.

/// Normal text (WCAG 1.4.3).
pub const TEXT: f64 = 4.5;
/// The mark or edge that identifies a control, and its state (WCAG 1.4.11).
pub const UI: f64 = 3.0;

/// The surfaces text is drawn on in the window.
const SURFACES: [&str; 7] = [
    "background",
    "sidebar.background",
    "muted.background",
    "secondary.background",
    "popover.background",
    "sidebar.accent.background",
    "list.hover.background",
];

/// The text colours drawn on every one of `SURFACES`.
const TEXTS: [&str; 9] = [
    "foreground",
    "muted.foreground",
    "sidebar.foreground",
    "secondary.foreground",
    "popover.foreground",
    "accent.foreground",
    "description_list.label.foreground",
    "tab.foreground",
    "table.head.foreground",
];

/// Further pairs, (text or mark, what it is drawn on, the bar), each named in both themes.
pub const CONTRAST_PAIRS: &[(&str, &str, f64)] = &[
    // the selected row (sidebar, a note in the list): its label and a muted line beside it
    ("foreground", "list.active.background", TEXT),
    ("sidebar.foreground", "list.active.background", TEXT),
    ("muted.foreground", "list.active.background", TEXT),
    // a search's matched letters in a list or a picker's popover, the row hovered or selected
    ("list.highlight.foreground", "background", TEXT),
    ("list.highlight.foreground", "popover.background", TEXT),
    ("list.highlight.foreground", "list.hover.background", TEXT),
    ("list.highlight.foreground", "list.active.background", TEXT),
    // text on a status fill: badges and buttons
    ("danger.foreground", "danger.background", TEXT),
    ("warning.foreground", "warning.background", TEXT),
    // status icons
    ("success.background", "background", UI),
    ("danger.background", "background", UI),
    // an off switch: its track on the surfaces switches sit on, and its thumb on the track
    ("switch.background", "background", UI),
    ("switch.background", "secondary.background", UI),
    ("switch.background", "popover.background", UI),
    ("switch.background", "muted.background", UI),
    ("background", "switch.background", UI),
];

/// Every pair checked for one theme: `TEXTS` on `SURFACES`, then `CONTRAST_PAIRS`.
pub fn pairs() -> impl Iterator<Item = (&'static str, &'static str, f64)> {
    TEXTS
        .iter()
        .flat_map(|t| SURFACES.iter().map(move |s| (*t, *s, TEXT)))
        .chain(CONTRAST_PAIRS.iter().copied())
}

/// `#rrggbb` (or `#rrggbbaa` when fully opaque) as `0xrrggbb`; anything else (a named colour, a see-through one)
/// is `None`.
#[must_use]
pub fn hex(s: &str) -> Option<u32> {
    let digits = s.strip_prefix('#')?;
    let rgb = match digits.len() {
        6 => digits,
        8 if digits[6..].eq_ignore_ascii_case("ff") => &digits[..6],
        _ => return None,
    };
    u32::from_str_radix(rgb, 16).ok()
}

/// WCAG's relative luminance of `0xrrggbb`.
#[must_use]
pub fn luminance(rgb: u32) -> f64 {
    let lin = |shift: u32| {
        let v = f64::from((rgb >> shift) & 0xff) / 255.;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(16) + 0.7152 * lin(8) + 0.0722 * lin(0)
}

/// WCAG's contrast ratio between two colours (1 to 21).
#[must_use]
pub fn ratio(a: u32, b: u32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Each pair of `pairs()` under its bar in one theme's `colors` (the JSON object), as a line naming it and its
/// ratio; a token missing or not an opaque hex is a failure too, so a pair can't pass by being unreadable.
#[must_use]
pub fn failures(colors: &serde_json::Value) -> Vec<String> {
    let get = |key: &str| colors.get(key).and_then(serde_json::Value::as_str).and_then(hex);
    pairs()
        .filter_map(|(fg, bg, need)| match (get(fg), get(bg)) {
            (Some(a), Some(b)) => {
                let r = ratio(a, b);
                (r < need).then(|| format!("{fg} on {bg}: {r:.2} < {need}"))
            }
            _ => Some(format!("{fg} on {bg}: not an opaque #rrggbb colour")),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{TEXT, failures, hex, ratio};

    fn theme(mode: &str) -> serde_json::Value {
        let set: serde_json::Value = serde_json::from_str(include_str!("../../assets/theme.json")).unwrap();
        set["themes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["mode"] == mode)
            .unwrap_or_else(|| panic!("no {mode} theme"))["colors"]
            .clone()
    }

    /// The maths against WCAG's own fixed points: black on white is 21:1, a colour on itself 1:1, and #767676 is
    /// the lightest grey that holds 4.5:1 on white.
    #[test]
    fn contrast_maths() {
        assert!((ratio(0, 0xffffff) - 21.).abs() < 1e-9);
        assert!((ratio(0x3077cd, 0x3077cd) - 1.).abs() < 1e-9);
        assert!(ratio(0x767676, 0xffffff) >= TEXT && ratio(0x777777, 0xffffff) < TEXT);
        assert_eq!(hex("#3077cd"), Some(0x3077cd));
        assert_eq!(hex("#3077cdff"), Some(0x3077cd));
        assert_eq!(hex("#3077cd33"), None, "see-through has no single contrast");
        assert_eq!(hex("blue-600"), None);
    }

    #[test]
    fn theme_contrast_light() {
        let bad = failures(&theme("light"));
        assert!(bad.is_empty(), "The light theme under WCAG AA:\n{}", bad.join("\n"));
    }

    #[test]
    fn theme_contrast_dark() {
        let bad = failures(&theme("dark"));
        assert!(bad.is_empty(), "The dark theme under WCAG AA:\n{}", bad.join("\n"));
    }
}
