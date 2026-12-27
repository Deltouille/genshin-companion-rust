//! Figures: a stat tile, a big number, a pity gauge, a label, a stat block.

use crate::StyledExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, Div, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, div,
    px, relative, rems,
};
use herogpui::theme::ActiveTheme as _;

/// A recessed tile inside a card, holding one figure: a label and its
/// detail on the left, the value large on the right (paimon.moe's counter).
/// The label may carry a badge after its text.
pub fn stat_tile(
    label: impl IntoElement,
    detail: impl IntoElement,
    value: impl IntoElement,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    div()
        .h_flex()
        .items_center()
        .gap_4()
        .px_4()
        .py_3()
        .rounded(crate::theme::inner_radius(cx))
        .bg(theme.colors.default.color)
        .child(
            div()
                .v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(div().h_flex().gap_2().child(label))
                .child(div().text_sm().text_color(theme.colors.muted).child(detail)),
        )
        .child(value)
}

/// A large, heavy number, as paimon.moe draws counts.
pub fn big_number(value: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_3xl()
        .font_weight(FontWeight::BLACK)
        .text_color(color)
        .child(value.into())
}

/// Where pity stands out of `hard` (the wish that guarantees the rarity): a
/// bar filled in `color`, and at `soft`, when known, a mark with its number
/// under it, where the odds start to climb. Hovering it says what the mark
/// is. A meter, not a progress bar: pity is no work under way.
///
/// Drawn here rather than with HeroGPUI's `Meter`, whose fill takes only the
/// theme's roles, not a rarity's colour: its track, though (8 px, the
/// `default` fill).
pub fn pity_gauge(
    id: impl Into<ElementId>,
    pity: u32,
    hard: u32,
    soft: Option<u32>,
    color: Hsla,
    cx: &App,
) -> Stateful<Div> {
    gauge(id.into(), Gauge::Full, pity, hard, soft, color, cx)
}

/// The same, 4 px thin and without the mark's number, for a line among many
/// (each 5★ of a history): the mark alone, at the same place on every line.
pub fn pity_bar(
    id: impl Into<ElementId>,
    pity: u32,
    hard: u32,
    soft: Option<u32>,
    color: Hsla,
    cx: &App,
) -> Stateful<Div> {
    gauge(id.into(), Gauge::Thin, pity, hard, soft, color, cx)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gauge {
    Full,
    Thin,
}

fn gauge(
    id: ElementId,
    kind: Gauge,
    pity: u32,
    hard: u32,
    soft: Option<u32>,
    color: Hsla,
    cx: &App,
) -> Stateful<Div> {
    let colors = &cx.theme().colors;
    let at = |wish: u32| relative((wish as f32 / hard.max(1) as f32).clamp(0., 1.));
    // The track's height, and the mark's: it stands out of the track by a
    // quarter of a rem each side, so it shows over the fill as well as over
    // the track.
    let (height, mark_height) = match kind {
        Gauge::Full => (rems(0.5), rems(1.)),
        Gauge::Thin => (rems(0.25), rems(0.75)),
    };
    let mark = soft.map(|soft| {
        div()
            .absolute()
            .left(at(soft))
            .top(rems(-0.25))
            .ml(px(-1.))
            .w(px(2.))
            .h(mark_height)
            .rounded_full()
            .bg(colors.muted)
    });
    let track = div()
        .relative()
        .w_full()
        .h(height)
        .rounded_full()
        .bg(colors.default.color)
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .h(height)
                .w(at(pity))
                .rounded_full()
                .bg(color),
        )
        .children(mark);
    // Its number centred under the mark.
    let number = soft.filter(|_| kind == Gauge::Full).map(|soft| {
        div().relative().w_full().h(rems(1.)).child(
            div()
                .absolute()
                .left(at(soft))
                .ml(rems(-1.))
                .w(rems(2.))
                .text_center()
                .text_xs()
                .text_color(colors.muted)
                .child(soft.to_string()),
        )
    });
    div()
        .id(id)
        .v_flex()
        .gap_1()
        .child(track)
        .children(number)
        .when_some(soft, |this, soft| {
            let text = SharedString::from(t!("ui-soft-pity", pity = soft));
            this.tooltip(move |window, cx| crate::Tooltip::new(text.clone()).build(window, cx))
        })
}

/// A small muted label above a value.
pub fn stat_label(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_xs()
        .text_color(cx.theme().colors.muted)
        .child(label.into())
}

/// A figure in DaisyUI's "stat" layout: a small title, a large value, and a
/// muted line under it.
pub fn stat(
    title: impl Into<SharedString>,
    value: impl IntoElement,
    description: impl IntoElement,
    cx: &App,
) -> Div {
    div()
        .v_flex()
        .gap_1()
        .child(stat_label(title, cx).text_sm())
        .child(value)
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().colors.muted)
                .child(description),
        )
}
