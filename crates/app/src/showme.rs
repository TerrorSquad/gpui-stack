//! Show me: the named controls a tour's step or a hint can point at, and the ring drawn over one. GPUI has no DOM to
//! query, so screens name their controls as they draw (`anchor`), the root forgets every name at the start of a
//! frame (`clear`), and the ring, drawn after the screen, reads this frame's bounds.

use crate::app::{Screen, SettingsPage};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AnyElement, App, BorderStyle, Bounds, DispatchPhase, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, MouseDownEvent, Pixels, Styled as _, Window, canvas, px, quad, transparent_black,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The screens Show me can go to; each is an `app::Screen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Notes,
    Settings,
}

impl Place {
    #[must_use]
    pub fn screen(self) -> Screen {
        match self {
            Place::Notes => Screen::Notes,
            Place::Settings => Screen::Settings(SettingsPage::Appearance),
        }
    }
}

/// How long the ring stays, on the executor's clock; any click or key takes it away sooner.
pub const RING_FOR: Duration = Duration::from_secs(3);
/// Said instead of a ring when the control isn't drawn.
pub const NOT_ON_SCREEN: &str = "That control isn't on screen right now.";
/// The ring sits this far outside the control.
const GAP: Pixels = px(4.);

/// Where a named control was drawn this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    /// Its whole box.
    pub bounds: Bounds<Pixels>,
    /// The part of it inside the window and every clip around it; empty when none shows.
    pub visible: Bounds<Pixels>,
}

/// This frame's named controls, and the ring painted over one. Emptied by the root at the start of each frame,
/// filled while the screens prepaint, read by the ring as it paints. A thread-local, not a GPUI global: setting a
/// global queues an effect, and this changes several times every frame.
#[derive(Default)]
pub struct Anchors {
    pub placed: HashMap<&'static str, Placed>,
    /// Where the ring was painted this frame: the tour's scrim leaves it clear, and tests read it.
    pub ring: Option<Bounds<Pixels>>,
}

thread_local! {
    static ANCHORS: RefCell<Anchors> = RefCell::default();
}

/// Reads or changes this frame's anchors.
pub fn with_anchors<R>(f: impl FnOnce(&mut Anchors) -> R) -> R {
    ANCHORS.with_borrow_mut(f)
}

/// The control Show me is pointing at, until `until`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ring {
    pub id: &'static str,
    pub until: Instant,
}

/// Forgets last frame's names, so nothing is ever ringed at bounds from an earlier frame. Returns where `id` was
/// last frame (the ☰ menu opens beside its button).
#[must_use]
pub fn clear(id: &str) -> Option<Bounds<Pixels>> {
    with_anchors(|a| std::mem::take(a).placed.get(id).map(|p| p.bounds))
}

/// `child`, named `id` for Show me. A transparent element: the child's own layout, so nothing moves.
pub fn anchor(id: &'static str, child: impl IntoElement) -> Anchor {
    Anchor {
        id,
        child: child.into_any_element(),
    }
}

pub struct Anchor {
    id: &'static str,
    child: AnyElement,
}

impl Element for Anchor {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let visible = bounds.intersect(&window.content_mask().bounds);
        with_anchors(|a| a.placed.insert(self.id, Placed { bounds, visible }));
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// What the ring does this frame with what the screens drew.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seen {
    /// Ring these bounds.
    Ring(Bounds<Pixels>),
    /// The control isn't drawn, or none of it shows: say so, no ring.
    Missing,
}

/// The ring's decision, pure.
#[must_use]
pub fn seen(placed: Option<Placed>) -> Seen {
    match placed {
        Some(p) if p.visible.size.width > px(0.) && p.visible.size.height > px(0.) => Seen::Ring(p.bounds.dilate(GAP)),
        _ => Seen::Missing,
    }
}

/// The ring over `ring`'s control, drawn after the screen. `done` hears `Missing` (after this frame) and the next
/// click (the ring goes).
pub fn ring<F: Fn(Seen, &mut Window, &mut App) + Clone + 'static>(
    ring: Option<Ring>,
    done: F,
    cx: &App,
) -> impl IntoElement + use<F> {
    let (color, radius) = (cx.theme().ring, cx.theme().radius);
    canvas(
        |_, _, _| {},
        move |_, (), window, cx| {
            let Some(ring) = ring else { return };
            let seen = seen(with_anchors(|a| a.placed.get(ring.id).copied()));
            let done = done.clone();
            match seen {
                Seen::Ring(bounds) => {
                    window.paint_quad(quad(
                        bounds,
                        radius + GAP,
                        transparent_black(),
                        px(2.),
                        color,
                        BorderStyle::Solid,
                    ));
                    with_anchors(|a| a.ring = Some(bounds));
                    window.on_mouse_event(move |_: &MouseDownEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture {
                            done(seen, window, cx);
                        }
                    });
                }
                Seen::Missing => window.defer(cx, move |window, cx| done(seen, window, cx)),
            }
        },
    )
    .absolute()
    .size_full()
}
