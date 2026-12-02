//! The control registry: every clickable control notes its id, kind, registry action and accessible name as it is
//! built (the `chrome` helpers do it), and the root starts each frame with the screen's name. Tests read the list:
//! the crawler clicks every control, the a11y test checks every one is named, the monkey picks from it.
//!
//! With `test-support` off each function is an empty `#[inline]` one and no list exists.

use crate::app::Screen;
use gpui_kit::ElementId;

/// What a noted control is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A button that acts where it is.
    Button,
    /// An on/off or one-of-several choice.
    Toggle,
    /// A row of a list.
    Row,
    /// Goes somewhere else (sidebar rows): the crawler checks it lands with no overlay open.
    Navigates,
    /// A text field: takes input rather than a click.
    Field,
}

/// The screen's name in the registry: an exhaustive match, so a new `Screen` doesn't compile until it has one.
#[must_use]
pub fn screen_name(screen: &Screen) -> &'static str {
    match screen {
        Screen::Notes => "notes",
        Screen::Settings(_) => "settings",
        Screen::Help => "help",
    }
}

#[cfg(feature = "test-support")]
mod imp {
    use super::{ElementId, Kind};
    use std::cell::RefCell;

    /// One control drawn this frame.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Control {
        pub id: ElementId,
        pub kind: Kind,
        /// Its registry action, when it runs one.
        pub action: Option<&'static str>,
        /// Its accessible name.
        pub label: String,
        /// The screen the frame drew (`screen_name`).
        pub screen: &'static str,
    }

    #[derive(Default)]
    struct Frame {
        screen: &'static str,
        controls: Vec<Control>,
    }

    thread_local! {
        static FRAME: RefCell<Frame> = RefCell::new(Frame::default());
    }

    pub fn begin_frame(screen: &'static str) {
        FRAME.with_borrow_mut(|f| {
            f.screen = screen;
            f.controls.clear();
        });
    }

    pub fn note(id: &ElementId, kind: Kind, action: Option<&'static str>, label: &str) {
        FRAME.with_borrow_mut(|f| {
            let screen = f.screen;
            f.controls.push(Control {
                id: id.clone(),
                kind,
                action,
                label: label.to_string(),
                screen,
            });
        });
    }

    /// What the last frame noted, in the order it was built.
    #[must_use]
    pub fn noted() -> Vec<Control> {
        FRAME.with_borrow(|f| f.controls.clone())
    }
}

#[cfg(feature = "test-support")]
pub use imp::{Control, begin_frame, note, noted};

/// Starts a frame's list on `screen` (the root, first thing in each render).
#[cfg(not(feature = "test-support"))]
#[inline]
pub fn begin_frame(_screen: &'static str) {}

/// Notes a control built this frame: its id, kind, the registry action it runs and its accessible name.
#[cfg(not(feature = "test-support"))]
#[inline]
pub fn note(_id: &ElementId, _kind: Kind, _action: Option<&'static str>, _label: &str) {}
