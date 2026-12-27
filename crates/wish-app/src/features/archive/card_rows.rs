//! The cards of an archive page in rows, only the rows near the window built.
//!
//! GPUI lays out every element of a view each time it draws it: on a hover,
//! a scroll, an animation frame of the sidebar or a drawer. The weapons' page
//! holds some 220 cards and the materials' 523, each a button with its own
//! hover and press: drawing them all took 20 to 30 ms a frame, under 60 frames
//! a second. A grid here is as tall as all its rows, and builds only those
//! within half a window of what shows; the others are empty room.
//!
//! The cards are all one size ([`card_rems`] wide, [`card_height`] tall), so a
//! row's place follows from its number. Where a grid sits on the page is read
//! from the frame before (it moves only by the scroll since, which the page's
//! [`ScrollHandle`] says); the page draws again on every scroll, so the rows
//! follow it. A grid found elsewhere than expected (a filter, a resize, the
//! first frame) asks for one more frame, with its rows chosen again.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, IntoElement, ParentElement as _, Pixels, ScrollHandle, SharedString,
    Styled as _, Window, canvas, div, px,
};
use wish_ui::StyledExt as _;

use super::shared::{card_height, card_rems};

/// The room between two cards, across and down, in rems (`gap_5`).
const GAP_REMS: f32 = 1.25;

/// The page's padding left and right of the grids, in rems (`px_6`).
const PADDING_REMS: f32 = 3.;

/// Where a grid was drawn last: its bounds, and the scroll's offset then.
type Placed = (Bounds<Pixels>, Pixels);

/// The rows of cards of one page: its scroll, and where each grid was drawn.
#[derive(Clone, Default)]
pub(super) struct CardRows {
    scroll: ScrollHandle,
    placed: Rc<RefCell<HashMap<SharedString, Placed>>>,
}

/// What a page knows of its room before its grids are laid out.
#[derive(Clone, Copy)]
pub(super) struct Room {
    rem: Pixels,
    /// The grids' width until one is drawn: the page's, without its padding.
    width: Pixels,
    /// The cards at the compact density's size.
    compact: bool,
}

impl Room {
    /// The cards at the compact density's size, or not.
    pub(super) fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl CardRows {
    /// The handle the page's scrolling body tracks (`track_scroll`).
    pub(super) fn scroll_handle(&self) -> &ScrollHandle {
        &self.scroll
    }

    /// The room the grids lay out in.
    pub(super) fn room(window: &Window, cx: &App) -> Room {
        let rem = window.rem_size();
        Room {
            rem,
            width: crate::shell::content_width(window, cx) - rem * PADDING_REMS,
            compact: false,
        }
    }

    /// The `count` cards `card` builds, in rows of as many as fit, only the
    /// rows near the window built. `id` names the grid on its page.
    pub(super) fn grid(
        &self,
        id: impl Into<SharedString>,
        count: usize,
        room: Room,
        mut card: impl FnMut(usize) -> AnyElement,
    ) -> AnyElement {
        let id = id.into();
        let rem = room.rem;
        let (card_width, gap) = (rem * card_rems(room.compact), rem * GAP_REMS);
        let pitch = card_height(rem, room.compact) + gap;
        let placed = self.placed.borrow().get(&id).copied();
        let width = placed
            .map(|(bounds, _)| bounds.size.width)
            .filter(|width| *width > px(0.))
            .unwrap_or(room.width);
        let columns = columns(width, card_width, gap);
        let rows = count.div_ceil(columns);
        let height = if rows == 0 {
            px(0.)
        } else {
            pitch * rows as f32 - gap
        };
        let viewport = self.scroll.bounds();
        // The grid's top now: where it was, moved by the scroll since.
        let expected = placed.map(|(bounds, offset_then)| {
            (
                bounds.top() + (self.scroll.offset().y - offset_then),
                bounds.size.width,
            )
        });
        let shown = match expected {
            Some((top, _)) if viewport.size.height > px(0.) => {
                let margin = viewport.size.height / 2.;
                rows_between(
                    viewport.top() - margin - top,
                    viewport.bottom() + margin - top,
                    pitch,
                    rows,
                )
            }
            // Before the page is first drawn: as many rows as a window holds.
            _ => 0..rows.min(8),
        };
        let (scroll, placed) = (self.scroll.clone(), self.placed.clone());
        let measure = canvas(
            move |bounds, window, _| {
                placed.borrow_mut().insert(id, (bounds, scroll.offset().y));
                // Not where it was expected (drawn for the first time, or moved
                // by a filter, a resize, a grid above it changing): its rows
                // were chosen for another place, so choose them again.
                let moved = expected.is_none_or(|(top, width)| {
                    (top - bounds.top()).abs() > px(0.5)
                        || (width - bounds.size.width).abs() > px(0.5)
                });
                if moved {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        div()
            .relative()
            .w_full()
            .h(height)
            .child(measure)
            .children(shown.map(|row| {
                let cards = row * columns..((row + 1) * columns).min(count);
                div()
                    .absolute()
                    .left_0()
                    .top(pitch * row as f32)
                    .h_flex()
                    .gap(gap)
                    .children(cards.map(&mut card))
            }))
            .into_any_element()
    }
}

/// How many cards `card` wide, `gap` apart, fit `width`: one at least.
fn columns(width: Pixels, card: Pixels, gap: Pixels) -> usize {
    let fit = ((width + gap) / (card + gap)).floor();
    // A window is never millions of cards wide; a NaN or a negative width
    // gives one column.
    if fit >= 1. { fit as usize } else { 1 }
}

/// The rows (`pitch` apart, `rows` of them) that reach between `from` and
/// `to`, measured from the grid's top.
fn rows_between(from: Pixels, to: Pixels, pitch: Pixels, rows: usize) -> std::ops::Range<usize> {
    let index = |at: Pixels| {
        let ix = (at / pitch).floor();
        if ix <= 0. { 0 } else { (ix as usize).min(rows) }
    };
    let first = index(from);
    let last = if to < px(0.) {
        0
    } else {
        (index(to) + 1).min(rows)
    };
    first.min(last)..last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_holds_the_cards_that_fit() {
        let (card, gap) = (px(132.), px(20.));
        assert_eq!(columns(px(131.), card, gap), 1);
        assert_eq!(columns(px(284.), card, gap), 2);
        assert_eq!(columns(px(283.), card, gap), 1);
        assert_eq!(columns(px(-10.), card, gap), 1);
    }

    #[test]
    fn the_rows_built_are_those_near_the_window() {
        let pitch = px(100.);
        // The window over the grid's rows 3 to 5.
        assert_eq!(rows_between(px(320.), px(560.), pitch, 20), 3..6);
        // Above the grid: from its first row.
        assert_eq!(rows_between(px(-400.), px(150.), pitch, 20), 0..2);
        // Below its end: none past the last.
        assert_eq!(rows_between(px(1500.), px(2500.), pitch, 20), 15..20);
        // The grid far below the window, or far above: none.
        assert_eq!(rows_between(px(-900.), px(-300.), pitch, 20), 0..0);
        assert_eq!(rows_between(px(3000.), px(3500.), pitch, 20), 20..20);
    }
}
