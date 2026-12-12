//! The tour on screen: a scrim over the window but the ringed control, Show me's own ring (drawn by the root, never a
//! second highlight) and a card beside it with the step's words, where the tour is, Back, Next or Done, and Skip
//! tour. The scrim takes every click, so a tour changes nothing; the card holds the keyboard (Right and Enter go on,
//! Left goes back, Tab goes round its buttons, Esc ends it through `app.back`). No animation. The tour lives on the
//! app (`GpuiStackApp::tour`), in memory only.

use crate::app::{GpuiStackApp, Screen};
use crate::chrome;
use crate::qa::Kind;
use crate::showme::{self, NOT_ON_SCREEN};
use crate::tours::{self, Step};
use gpui_kit::base::FocusTrapElement as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _};
use gpui_kit::{
    AnyElement, App, Bounds, Context, FocusHandle, FontWeight, Global, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, ParentElement as _, Pixels, Point, Size, Styled as _, TestSupportExt as _, Window,
    canvas, div, fill, point, px, rems,
};

/// The key context the card sets while it has the keyboard.
pub const TOUR: &str = "Tour";

/// Room between the card and the ring, and between the card and the window's edge.
pub const GAP: Pixels = px(12.);

/// The least the scrim dims: a theme's `overlay` can be all but invisible, and a tour's clicks would seem to go
/// nowhere for no reason.
pub const SCRIM_ALPHA: f32 = 0.3;

/// A tour on screen. Memory only: nothing about it is saved.
pub struct Touring {
    /// The steps this system shows (the ☰ step only where the menu is drawn).
    pub steps: Vec<&'static Step>,
    pub at: usize,
    /// The screen it began on: every way of ending it comes back here.
    pub start: Screen,
    /// What had the keyboard when it began, which has it again after.
    pub back: Option<FocusHandle>,
    /// The card's: it holds the keyboard while the tour shows.
    pub focus: FocusHandle,
    /// This step's control isn't drawn: the card says so, in Show me's words, and Next still works.
    pub missing: bool,
}

impl Touring {
    #[must_use]
    pub fn step(&self) -> &'static Step {
        self.steps[self.at]
    }

    #[must_use]
    pub fn last(&self) -> bool {
        self.at + 1 >= self.steps.len()
    }
}

/// Where the ring and the card were drawn in the last frame: the next frame places the card from them, and draws
/// once more when they moved (a step's control is found while its frame paints).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TourDrawn {
    pub ring: Option<Bounds<Pixels>>,
    pub card: Option<Bounds<Pixels>>,
}

impl Global for TourDrawn {}

/// Where the card goes, pure: beside the ring on the first side with room for it (right, left, below, above), inside
/// the window and clear of the ring; with no side wide enough, below or above (where there is more room) and kept
/// in the window; with no ring, in the middle.
#[must_use]
pub fn card_at(ring: Option<Bounds<Pixels>>, card: Size<Pixels>, window: Size<Pixels>) -> Point<Pixels> {
    let (gap, cw, ch, ww, wh) = (
        f32::from(GAP),
        f32::from(card.width),
        f32::from(card.height),
        f32::from(window.width),
        f32::from(window.height),
    );
    // as far along as `v`, but inside the window (the top-left edge wins in a window too small for it)
    let clamp = |v: f32, len: f32, max: f32| v.min(max - len - gap).max(gap);
    let Some(r) = ring else {
        return point(px(((ww - cw) / 2.).max(gap)), px(((wh - ch) / 2.).max(gap)));
    };
    let (left, top, right, bottom) = (
        f32::from(r.left()),
        f32::from(r.top()),
        f32::from(r.right()),
        f32::from(r.bottom()),
    );
    let fits = |x: f32, y: f32| x >= gap && y >= gap && x + cw <= ww - gap && y + ch <= wh - gap;
    let beside_y = clamp(top, ch, wh);
    let along_x = clamp(left, cw, ww);
    let sides = [
        (right + gap, beside_y),
        (left - gap - cw, beside_y),
        (along_x, bottom + gap),
        (along_x, top - gap - ch),
    ];
    let (x, y) = sides.into_iter().find(|&(x, y)| fits(x, y)).unwrap_or_else(|| {
        if wh - bottom >= top {
            (along_x, clamp(bottom + gap, ch, wh))
        } else {
            (along_x, clamp(top - gap - ch, ch, wh))
        }
    });
    point(px(x), px(y))
}

/// The scrim's colour: the theme's `overlay`, at least `SCRIM_ALPHA` opaque.
#[must_use]
pub fn scrim_colour(overlay: gpui_kit::Hsla) -> gpui_kit::Hsla {
    gpui_kit::Hsla {
        a: overlay.a.max(SCRIM_ALPHA),
        ..overlay
    }
}

/// The tour over the window: the scrim with the ring's box left clear, and the card. `None` with no tour.
pub fn overlay(app: &GpuiStackApp, window: &mut Window, cx: &mut Context<GpuiStackApp>) -> Option<AnyElement> {
    let t = app.tour.as_ref()?;
    let drawn = cx.try_global::<TourDrawn>().copied().unwrap_or_default();
    // until the card has been drawn once, a guess at its size: the next frame has the real one
    let size = drawn.card.map_or_else(
        || gpui_kit::size(rems(22.).to_pixels(window.rem_size()), px(200.)),
        |b| b.size,
    );
    let at = card_at(drawn.ring.filter(|_| !t.missing), size, window.viewport_size());
    let placed_from = (drawn.ring, drawn.card.map(|b| b.size));
    Some(
        div()
            .id("tour")
            .test_support()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            // the scrim takes every click and wheel: nothing under it acts while the tour shows
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(scrim(placed_from, cx))
            .child(card(t, at, window, cx))
            .into_any_element(),
    )
}

/// The scrim: four quads round this frame's ring, the whole window without one. It notes where the ring and the
/// card were drawn, and draws once more when the card was placed from older ones.
fn scrim(
    placed_from: (Option<Bounds<Pixels>>, Option<Size<Pixels>>),
    cx: &mut Context<GpuiStackApp>,
) -> impl IntoElement + use<> {
    let colour = scrim_colour(cx.theme().overlay);
    let app = cx.weak_entity();
    canvas(
        |_, _, _| {},
        move |bounds, (), window, cx| {
            let ring = showme::with_anchors(|a| a.ring);
            match ring {
                Some(r) => {
                    let (l, t, rr, b) = (r.left(), r.top(), r.right(), r.bottom());
                    let (wl, wt, wr, wb) = (bounds.left(), bounds.top(), bounds.right(), bounds.bottom());
                    for q in [
                        Bounds::from_corners(point(wl, wt), point(wr, t)),
                        Bounds::from_corners(point(wl, b), point(wr, wb)),
                        Bounds::from_corners(point(wl, t), point(l, b)),
                        Bounds::from_corners(point(rr, t), point(wr, b)),
                    ] {
                        if q.size.width > px(0.) && q.size.height > px(0.) {
                            window.paint_quad(fill(q, colour));
                        }
                    }
                }
                None => window.paint_quad(fill(bounds, colour)),
            }
            let card = cx.try_global::<TourDrawn>().and_then(|d| d.card);
            cx.set_global(TourDrawn { ring, card });
            // the card was placed from an older ring or size: once more, from these
            if (ring, card.map(|b| b.size)) != placed_from {
                let app = app.clone();
                window.defer(cx, move |_, cx| {
                    let _ = app.update(cx, |_, cx| cx.notify());
                });
            }
        },
    )
    .absolute()
    .size_full()
}

/// The card at `at`: the step's title and where the tour is, its words (keys as bound now), Show me's words when its
/// control isn't drawn, then Skip tour, Back and Next (Done on the last). It holds the keyboard, Tab kept inside.
fn card(t: &Touring, at: Point<Pixels>, window: &mut Window, cx: &mut Context<GpuiStackApp>) -> impl IntoElement {
    let step = t.step();
    let theme = cx.theme();
    // the card's own box, measured as it is laid out
    let measure = canvas(
        |bounds, _, cx: &mut App| {
            let mut d = cx.try_global::<TourDrawn>().copied().unwrap_or_default();
            d.card = Some(bounds);
            cx.set_global(d);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full();
    let body = crate::actions::fill_keys_plain(step.body, |id| crate::actions::keys_for(id, window));
    let head = div()
        .flex()
        .items_baseline()
        .justify_between()
        .gap_3()
        .child(div().min_w_0().font_weight(FontWeight::SEMIBOLD).child(step.title))
        .child(
            div()
                .id("tour-progress")
                .test_support()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(tours::progress(t.at, t.steps.len())),
        );
    let buttons = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            chrome::button("tour-skip", "Skip tour", Kind::Button)
                .ghost()
                .small()
                .on_click(cx.listener(|app, _, window, cx| app.end_tour(window, cx))),
        )
        .child(div().flex_1())
        .child(
            chrome::button("tour-back", "Back", Kind::Button)
                .outline()
                .small()
                .disabled(t.at == 0)
                .on_click(cx.listener(|app, _, window, cx| app.tour_back(window, cx))),
        )
        .child(
            chrome::button("tour-next", if t.last() { "Done" } else { "Next" }, Kind::Button)
                .primary()
                .small()
                .on_click(cx.listener(|app, _, window, cx| app.tour_next(window, cx))),
        );
    div()
        .id("tour-card")
        .test_support()
        .track_focus(&t.focus)
        .key_context(TOUR)
        .on_key_down(cx.listener(card_key))
        .absolute()
        .left(at.x)
        .top(at.y)
        .w(rems(22.))
        .max_w(window.viewport_size().width - GAP * 2.)
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .shadow_lg()
        .child(measure)
        .child(head)
        .child(body)
        .children(t.missing.then(|| {
            div()
                .id("tour-missing")
                .test_support()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(NOT_ON_SCREEN)
        }))
        .child(buttons)
        .focus_trap("tour-card", &t.focus)
}

/// The card's keys: Right and Enter go on, Left goes back, Tab and Shift-Tab go round its buttons.
fn card_key(app: &mut GpuiStackApp, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<GpuiStackApp>) {
    match e.keystroke.key.as_str() {
        "right" | "enter" => app.tour_next(window, cx),
        "left" => app.tour_back(window, cx),
        "tab" => {
            if let Some(t) = &app.tour {
                tab_within(&t.focus, !e.keystroke.modifiers.shift, window, cx);
            }
        }
        _ => return,
    }
    cx.stop_propagation();
}

/// Tab (or Shift-Tab with `forward` false) to the next stop inside `card`, never out to what the scrim covers.
/// gpui-kit's `Root` keeps Tab in the card's `focus_trap` too; this holds the card where no `Root` handles Tab.
pub fn tab_within(card: &FocusHandle, forward: bool, window: &mut Window, cx: &mut App) {
    let advance = if forward {
        Window::focus_next
    } else {
        Window::focus_prev
    };
    advance(window, cx);
    // the window's tab order once round at most: a stop seen twice means none inside the card was reachable
    let mut seen = Vec::new();
    while !card.contains_focused(window, cx) {
        let at = window.focused(cx);
        if seen.contains(&at) {
            card.focus(window, cx);
            return;
        }
        seen.push(at);
        advance(window, cx);
    }
}
