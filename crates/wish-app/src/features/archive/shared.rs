//! What the character and weapon pages share: the hero banner, the facts,
//! a level badge, a table of stats, a list of materials, a card's corner
//! buttons, a list's section titles, and versions as numbers.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Div, FontWeight, ImageSource, InteractiveElement as _, IntoElement,
    MouseButton, ObjectFit, ParentElement as _, Pixels, SharedString, Styled as _,
    StyledImage as _, Window, canvas, div, img, linear_color_stop, linear_gradient, rems,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::planner::{MaterialId, PlannerData};
use wish_ui::Button;
use wish_ui::IconName;
use wish_ui::StyledExt as _;

use crate::app::images::Images;
use gpui::StatefulInteractiveElement as _;
use wish_ui::{MaterialTile, badge, format};

/// The hero's least height, in rems: it grows with what it holds.
const HERO_REMS: f32 = 22.;

/// How tall a page's banner was drawn last: its layers (the backdrop, the
/// fade, the art) take that height, which what it holds sets. Each page
/// keeps its own.
#[derive(Clone, Default)]
pub(super) struct HeroHeight(Rc<Cell<Option<Pixels>>>);

/// A page's banner: `info` on the left; on the right `art` (with its width
/// as a share of its height, and how many times the banner's least height it
/// is drawn, cropped by the banner), in the room the text leaves and
/// centred down; under both `backdrop`, a blurred copy of the art faded into
/// the card under the text. `width` is the page's, `text` the share of it
/// the text takes when the art is beside it. The banner is as tall as
/// `info` makes it, [`HERO_REMS`] at least; the layers follow it a frame
/// later (`drawn`).
pub(super) fn hero_banner(
    info: Div,
    art: Option<(ImageSource, f32, f32)>,
    backdrop: Option<ImageSource>,
    (width, text, drawn): (Pixels, f32, &HeroHeight),
    window: &Window,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let least = window.rem_size() * HERO_REMS;
    let height = drawn.0.get().map_or(least, |drawn| drawn.max(least));
    // The art beside the text when there is room for both.
    let beside = width > window.rem_size() * 52.;
    let surface = theme.colors.surface.background;
    let layer = || div().absolute().top_0().left_0().w(width).h(height);
    // Clipping is rectangular: each layer rounds its own corners.
    let backdrop = backdrop.map(|image| {
        // Three times as wide as tall at least, centred: an image cut to a
        // box narrower than it painted a strip above the banner (a banner
        // made tall by what it holds, under a 2:1 art), one cut at its top
        // and bottom doesn't.
        let backdrop_width = width.max(height * 3.);
        layer()
            .rounded(wish_ui::theme::inner_radius(cx))
            .overflow_hidden()
            .opacity(0.85)
            .child(
                img(image)
                    .absolute()
                    .top_0()
                    .left((width - backdrop_width) / 2.)
                    .w(backdrop_width)
                    .h(height)
                    .aspect_ratio(backdrop_width / height)
                    .object_fit(ObjectFit::Cover),
            )
    });
    // Solid under the text, clear under the art.
    let fade = layer()
        .rounded(wish_ui::theme::inner_radius(cx))
        .bg(linear_gradient(
            90.,
            linear_color_stop(surface, text - 0.35),
            linear_color_stop(surface.opacity(0.), if beside { text + 0.2 } else { 1.4 }),
        ));
    let art = art.filter(|_| beside).map(|(art, ratio, scale)| {
        let art_height = (least * scale).min(width * 0.9 / ratio);
        let art_width = art_height * ratio;
        // A little left of the middle of the room the text leaves: three
        // quarters across beside a text taking 55 %.
        let centre = text + (1. - text) * 0.47;
        div()
            .absolute()
            .left(width * centre - art_width / 2.)
            .top((height - art_height) / 2.)
            .child(
                img(art)
                    .w(art_width)
                    .h(art_height)
                    .aspect_ratio(ratio)
                    .object_fit(ObjectFit::Contain),
            )
    });
    // What `info` makes the banner, for the layers of the next frame.
    let cell = drawn.0.clone();
    let measure = canvas(
        move |bounds, window, _| {
            if cell.get() != Some(bounds.size.height) {
                cell.set(Some(bounds.size.height));
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0();
    div()
        .relative()
        .w(width)
        .min_h(least)
        .rounded(wish_ui::theme::inner_radius(cx))
        .overflow_hidden()
        .bg(surface)
        .when(!theme.is_dark(), |this| {
            this.border_1().border_color(theme.colors.border)
        })
        .children(backdrop)
        .child(fade)
        .children(art)
        .child(
            info.relative()
                .v_flex()
                .justify_center()
                .gap_4()
                .min_h(least)
                .w(if beside { width * text } else { width })
                .p_6()
                .child(measure),
        )
}

/// Facts on one line, as it wraps, a dot between them: a value alone where
/// it says what it is (an element, a region), else after its muted label
/// ("Released in 7.1"); those without a value left out.
pub(super) fn facts_line(facts: &[(Option<String>, Option<String>)], cx: &App) -> Div {
    let muted = cx.theme().colors.muted;
    let mut line = div().h_flex().flex_wrap().gap_x_2().gap_y_1().text_sm();
    let shown = facts
        .iter()
        .filter_map(|(label, value)| Some((label, value.as_ref()?)));
    for (ix, (label, value)) in shown.enumerate() {
        if ix > 0 {
            line = line.child(div().text_color(muted).child("·"));
        }
        line = line.child(
            div()
                .h_flex()
                .gap_1()
                .children(
                    label
                        .clone()
                        .map(|label| div().text_color(muted).child(label)),
                )
                .child(value.clone()),
        );
    }
    line
}

/// Facts in two columns of label and value; those without a value left out.
pub(super) fn facts_grid(facts: &[(String, Option<String>)], cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .grid()
        .grid_cols(2)
        .gap_x_6()
        .gap_y_1()
        .text_sm()
        .children(facts.iter().filter_map(|(label, value)| {
            let value = value.as_ref()?;
            Some(
                div()
                    .h_flex()
                    .gap_2()
                    .child(
                        div()
                            .w(rems(6.5))
                            .flex_shrink_0()
                            .text_color(theme.colors.muted)
                            .child(label.clone()),
                    )
                    .child(div().truncate().child(value.clone())),
            )
        }))
}

/// A small primary badge for the level a slider is at.
pub(super) fn level_badge(text: &str, cx: &App) -> Div {
    let theme = cx.theme();
    badge(
        text.to_owned(),
        (
            theme.colors.accent.color,
            theme.colors.accent.color.opacity(0.16),
        ),
        cx,
    )
    .text_sm()
}

/// Two columns: a muted label, the value on the right.
pub(super) fn table<L: Into<SharedString>>(
    rows: impl IntoIterator<Item = (L, String)>,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    div()
        .v_flex()
        .children(rows.into_iter().map(|(label, value)| {
            div()
                .h_flex()
                .justify_between()
                .gap_4()
                .py_1p5()
                .border_t_1()
                .border_color(theme.colors.border)
                .child(div().text_color(theme.colors.muted).child(label.into()))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(value))
        }))
}

/// The materials of a cost as the game shows them, in its inventory order.
pub(super) fn materials(
    need: &BTreeMap<MaterialId, u64>,
    planner: &PlannerData,
    images: &Images,
    cx: &App,
) -> AnyElement {
    let mut items: Vec<_> = need
        .iter()
        .filter_map(|(&id, &count)| Some((planner.material(id)?, count)))
        .collect();
    if items.is_empty() {
        return div()
            .text_sm()
            .text_color(cx.theme().colors.muted)
            .child(t!("archive-nothing-to-spend"))
            .into_any_element();
    }
    items.sort_by_key(|(material, _)| (material.sort, material.id));
    div()
        .h_flex()
        .flex_wrap()
        .gap_2()
        .children(items.into_iter().map(|(material, count)| {
            div()
                .id(SharedString::from(format!("material-{}", material.id)))
                .child(MaterialTile::new(
                    images.material(material),
                    material.rarity,
                    format::compact(count),
                ))
                .tooltip({
                    let text = SharedString::from(t!(
                        "archive-material",
                        count = count,
                        name = material.name.as_str()
                    ));
                    move |window, cx| wish_ui::Tooltip::new(text.clone()).build(window, cx)
                })
        }))
        .into_any_element()
}

/// A list card's width, and its picture's height, in rems: the same on every
/// archive page (the user's ask on 2026-11-17).
pub(super) const CARD_REMS: f32 = 8.25;

/// The strip under a card's picture, in rems: its padding (`py_1p5`) and a
/// line of small text (GPUI's line height, 1.618 times the size). Fixed, so
/// that every card is as tall and a row's place follows from its number
/// ([`CardRows`](super::card_rows::CardRows)).
const STRIP_REMS: f32 = 0.75 + 0.875 * std::f32::consts::GOLDEN_RATIO;

/// A compact list card's width and picture's height, in rems: more a row
/// (the characters' "Compact" density, the user's ask on 2026-12-27).
pub(super) const COMPACT_CARD_REMS: f32 = 6.5;

/// A list card's width (and its picture's height), in rems.
pub(super) fn card_rems(compact: bool) -> f32 {
    if compact {
        COMPACT_CARD_REMS
    } else {
        CARD_REMS
    }
}

/// A list card's height.
pub(super) fn card_height(rem: Pixels, compact: bool) -> Pixels {
    rem * (card_rems(compact) + STRIP_REMS)
}

/// The group a list card is, for what it shows only while hovered.
pub(super) const CARD_GROUP: &str = "item-card";

/// `element` shown only while its card is hovered, or while the keyboard
/// is in it (`focus` is the wrapper's, tracked so that the button in it
/// being focused shows it): a card's secondary buttons, out of the picture's
/// way otherwise.
pub(super) fn shown_on_hover(element: impl IntoElement, focus: &gpui::FocusHandle) -> Div {
    div()
        .track_focus(focus)
        .opacity(0.)
        .group_hover(CARD_GROUP, |style| style.opacity(1.))
        .in_focus(|style| style.opacity(1.))
        .child(element)
}

/// What a list card shows: the picture on its rarity tile, with an icon top
/// left, buttons top right, what the account has bottom left and a dot for
/// "new" bottom right; the name under it, on the raised strip.
pub(super) struct ItemCard {
    /// The button's id.
    pub id: SharedString,
    pub icon: Option<ImageSource>,
    pub rarity: u8,
    /// Not owned: the tile and picture faded, the strip muted, the name
    /// muted.
    pub owned: bool,
    pub name: String,
    /// What a screen reader says of it ("new" added for a new one).
    pub label: String,
    pub top_left: Option<AnyElement>,
    pub corner: Option<AnyElement>,
    /// What the account has of it: "Lv. 90 · C2", "R3 · ×2", a count.
    pub summary: Option<String>,
    pub new: bool,
    /// The compact density's size.
    pub compact: bool,
}

/// A list card, the same on every archive page: the caller adds what a
/// click does.
pub(super) fn item_card(card: ItemCard, cx: &App) -> Button {
    let theme = cx.theme();
    let (strip_text, strip) = wish_ui::theme::tile_label(cx);
    let owned = card.owned;
    let tile = wish_ui::theme::stars_tile(card.rarity, cx);
    let picture = div()
        .relative()
        .w_full()
        .h(rems(card_rems(card.compact)))
        .rounded_t(wish_ui::theme::inner_radius(cx))
        // Faded with its picture: the card reads as one not owned.
        .bg(if owned { tile } else { tile.opacity(0.4) })
        .children(card.icon.map(|icon| {
            img(icon)
                .size_full()
                .object_fit(ObjectFit::Contain)
                .when(!owned, |this| this.opacity(0.5))
        }))
        .children(
            (card.top_left).map(|icon| div().absolute().top_1().left_1().size_6().child(icon)),
        )
        // A press on a corner button stays there: the card under it would
        // take it too and play its own press (shrinking a little, which moves
        // the button from under the pointer before the release).
        .children((card.corner).map(|corner| {
            div()
                .id("corner")
                .absolute()
                .top_1()
                .right_1()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(corner)
        }))
        .child(
            div()
                .absolute()
                .bottom_1()
                .left_1()
                .right_1()
                .h_flex()
                .gap_1()
                .children(card.summary.map(|text| {
                    badge(
                        text,
                        (
                            theme.colors.foreground,
                            theme.colors.background.opacity(0.85),
                        ),
                        cx,
                    )
                }))
                .child(div().flex_1())
                // New: a dot, ringed with the page's colour to read over any
                // picture (the badge it replaces crowded the level, the
                // user's ask on 2026-12-27). The label and the tooltip say it.
                .when(card.new, |this| {
                    this.child(
                        div()
                            .size_3()
                            .flex_none()
                            .mr_1()
                            .rounded_full()
                            .border_2()
                            .border_color(theme.colors.background)
                            .bg(theme.colors.accent.color),
                    )
                }),
        );
    let label = if card.new {
        t!("archive-new-label", label = card.label.as_str())
    } else {
        card.label
    };
    wish_ui::button(card.id)
        .quiet(cx)
        .p_0()
        .w(rems(card_rems(card.compact)))
        // Its height given, not taken from its content: while a press plays,
        // HeroGPUI lays a button sized by its content out at the control's
        // 32 px, centred in the row, and a press anywhere else on the card
        // was lost (`gpui.md`).
        .h(rems(card_rems(card.compact) + STRIP_REMS))
        .rounded(wish_ui::theme::inner_radius(cx))
        .cursor_pointer()
        .accessibility_label(label)
        .child(
            div()
                // What only shows while the card is hovered looks for it.
                .group(CARD_GROUP)
                .v_flex()
                .w_full()
                .rounded(wish_ui::theme::inner_radius(cx))
                .bg(if owned {
                    strip
                } else {
                    theme.colors.default.color
                })
                .child(picture)
                .child(
                    div()
                        .w_full()
                        .h(rems(STRIP_REMS))
                        .px_2()
                        .py_1p5()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_center()
                        .truncate()
                        .text_color(if owned {
                            strip_text
                        } else {
                            theme.colors.muted
                        })
                        .child(card.name),
                ),
        )
}

/// A card's tooltip: its whole name, for one the strip cuts, and whether it
/// is new (the dot says so only by its colour and place).
pub(super) fn card_tip(name: &str, new: bool) -> String {
    if new {
        t!("archive-new-name", name = name)
    } else {
        name.to_owned()
    }
}

/// A small round button in a card's corner, on a veil of the page's colour
/// so it reads over any picture.
pub(super) fn corner_button(
    id: impl Into<SharedString>,
    icon: IconName,
    label: String,
    cx: &App,
) -> Button {
    let theme = cx.theme();
    wish_ui::button(gpui::ElementId::Name(id.into()))
        .quiet(cx)
        .small()
        .size_7()
        .rounded(theme.layout.field_radius)
        .bg(theme.colors.background.opacity(0.8))
        .icon(icon)
        .tooltip(label.clone())
        .accessibility_label(label)
        .cursor_pointer()
}

/// A part of the list: its name and how many it holds, as a chip.
pub(super) fn section_title(title: String, count: usize, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .h_flex()
        .gap_2()
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(badge(
            count.to_string(),
            (theme.colors.default.foreground, theme.colors.default.color),
            cx,
        ))
}

/// "4.10" → (4, 10), so versions sort as numbers.
pub(super) fn release(version: &str) -> (u32, u32) {
    let mut parts = version.split('.').map(|p| p.parse().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::Duration;

    use gpui::{
        AnyWindowHandle, AppContext as _, Context, HeadlessAppContext, IntoElement, Modifiers,
        MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, NoopTextSystem,
        ParentElement as _, PlatformInput, Render, Styled as _, Window, div, point, px, size,
    };
    use wish_ui::StyledExt as _;

    use super::{ItemCard, card_height, item_card};

    /// A row holding one card, centred down the row as a grid's row centres
    /// its cards.
    struct Row {
        clicks: Rc<Cell<u32>>,
    }

    impl Render for Row {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let clicks = self.clicks.clone();
            let card = ItemCard {
                id: "card".into(),
                icon: None,
                rarity: 5,
                owned: true,
                name: "Furina".to_owned(),
                label: "Furina".to_owned(),
                top_left: None,
                corner: None,
                summary: Some("Lv. 90 · C0".to_owned()),
                new: false,
                compact: false,
            };
            div()
                .size_full()
                .h_flex()
                .child(item_card(card, cx).on_click(move |_, _, _| clicks.set(clicks.get() + 1)))
        }
    }

    /// A press and its release at `y`, with frames drawn while it is held
    /// (the press plays in them).
    fn click(cx: &mut HeadlessAppContext, window: AnyWindowHandle, y: f32) {
        let at = point(px(60.), px(y));
        let mut send = |event: PlatformInput| {
            cx.update_window(window, |_, window, cx| {
                window.dispatch_event(event, cx);
                window.draw(cx).clear(cx);
            })
            .expect("the window is open");
            cx.run_until_parked();
        };
        send(PlatformInput::MouseMove(MouseMoveEvent {
            position: at,
            pressed_button: None,
            modifiers: Modifiers::default(),
        }));
        send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }));
        for _ in 0..4 {
            cx.advance_clock(Duration::from_millis(60));
            cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx))
                .expect("the window is open");
            cx.run_until_parked();
        }
        cx.update_window(window, |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    button: MouseButton::Left,
                    position: at,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .expect("the window is open");
        cx.run_until_parked();
    }

    /// While a press plays, HeroGPUI takes a button's content out of the
    /// layout; a card sized by its content then took clicks only in a band
    /// across its middle, and a press on its picture or its name opened
    /// nothing.
    #[test]
    fn a_card_takes_a_press_anywhere_on_it() {
        let mut cx = HeadlessAppContext::new(Arc::new(NoopTextSystem::new()));
        cx.update(wish_ui::init);
        let clicks = Rc::new(Cell::new(0));
        let for_row = clicks.clone();
        let window: AnyWindowHandle = cx
            .open_window(size(px(400.), px(400.)), move |_, cx| {
                cx.new(|_| Row { clicks: for_row })
            })
            .expect("the window opens headless")
            .into();
        let rem = cx
            .update_window(window, |_, window, cx| {
                window.draw(cx).clear(cx);
                window.rem_size()
            })
            .expect("the window is open");
        // The card centred down the 400 px window: a press 8 px inside its
        // top edge (the picture), then 8 px inside its bottom one (the name).
        let height = f32::from(card_height(rem, false));
        let top = (400. - height) / 2.;
        click(&mut cx, window, top + 8.);
        assert_eq!(clicks.get(), 1, "a press on the picture opens the page");
        click(&mut cx, window, top + height - 8.);
        assert_eq!(clicks.get(), 2, "a press on the name opens the page");
    }
}
