//! The latest 5★ over every banner type, newest first: as many as a row
//! holds, each with its picture, its pity, its banner type and how its 50/50
//! went, said in words. "See all" lists every one in a dialog.

use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, ImageSource, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div, rems,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::data::GameData;
use wish_core::engine::{Analysis, RateUpOutcome};
use wish_core::model::{Pool, Rarity};
use wish_ui::StyledExt as _;
use wish_ui::{
    PullLine, Tooltip, button, card, card_title, format, item_tile, open_pull_list, outcome_badge,
};

use crate::app::images::Images;

/// The width of one in the row, in rem: its picture, then a name of about
/// fifteen letters before it is cut.
pub(super) const TILE_REMS: f32 = 13.;

/// A 5★ as the row and the dialog show it.
pub(super) struct FiveStar {
    name: String,
    pool: Pool,
    pity: u32,
    outcome: Option<RateUpOutcome>,
    date: String,
    /// The banner it fell on, when the game data knows it.
    banner: Option<String>,
    icon: Option<ImageSource>,
}

/// Every 5★ of the account, newest first.
pub(super) fn five_stars(
    analysis: &Analysis,
    data: Option<&GameData>,
    images: &Images,
) -> Vec<FiveStar> {
    let mut fives: Vec<FiveStar> = analysis
        .pulls_of(Rarity::Five)
        .into_iter()
        .map(|(pool, pull)| FiveStar {
            name: wish_core::i18n::item_name(&pull.wish.name).to_owned(),
            pool,
            pity: pull.pity.unwrap_or(0),
            outcome: pull.rate_up.map(|rate_up| rate_up.outcome()),
            date: format::date(&pull.wish.time.naive()),
            banner: data
                .zip(pull.banner)
                .and_then(|(data, ix)| data.banners.for_pool(pool).get(ix))
                .map(|banner| banner.name.clone()),
            icon: images.item(&pull.wish),
        })
        .collect();
    fives.reverse();
    fives
}

/// The card: the latest `columns` 5★ in a row, and "See all".
pub(super) fn latest_fives(fives: Rc<Vec<FiveStar>>, columns: usize, cx: &App) -> impl IntoElement {
    let muted = cx.theme().colors.muted;
    let title = card_title(t!("overview-latest-fives"), cx);
    if fives.is_empty() {
        return card(cx).p_4().gap_3().child(title).child(
            div()
                .text_sm()
                .text_color(muted)
                .child(t!("overview-no-five")),
        );
    }
    let all = fives.clone();
    let see_all = button("all-fives")
        .label(t!("overview-see-all"))
        .small()
        .quiet(cx)
        .on_click(move |_, window, cx| open_all(all.clone(), window, cx));
    let tiles = fives
        .iter()
        .take(columns)
        .enumerate()
        .map(|(ix, five)| tile(five, ix, cx));
    card(cx).p_4().gap_3().child(title.child(see_all)).child(
        div()
            .grid()
            .grid_cols(columns.max(1) as u16)
            .gap_4()
            .children(tiles),
    )
}

/// One in the row: its picture, its name, its pity and the 50/50's
/// outcome, its banner type. Hovering it says its whole name, when, and on
/// which banner.
fn tile(five: &FiveStar, ix: usize, cx: &App) -> impl IntoElement {
    let muted = cx.theme().colors.muted;
    // The name first: the tile cuts a long one.
    let about: SharedString = [five.name.clone(), five.date.clone()]
        .into_iter()
        .chain(five.banner.clone())
        .collect::<Vec<_>>()
        .join(" · ")
        .into();
    div()
        .id(ElementId::NamedInteger("latest-five".into(), ix as u64))
        .h_flex()
        .gap_3()
        .min_w_0()
        .child(item_tile(Rarity::Five, five.icon.clone(), rems(3.), cx))
        .child(
            div()
                .v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .child(five.name.clone()),
                )
                .child(
                    div()
                        .h_flex()
                        .gap_2()
                        .text_sm()
                        .child(t!("overview-pity", pity = five.pity))
                        .children(five.outcome.map(|outcome| outcome_badge(outcome, cx))),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .truncate()
                        .child(five.pool.short_name()),
                ),
        )
        .tooltip(move |window, cx| Tooltip::new(about.clone()).build(window, cx))
}

/// Every 5★ in a dialog, newest first, a line each: under its name, its
/// banner type and banner.
pub(super) fn open_all(fives: Rc<Vec<FiveStar>>, window: &mut gpui::Window, cx: &mut App) {
    let lines: Vec<PullLine> = fives
        .iter()
        .map(|five| PullLine {
            rarity: Rarity::Five,
            icon: five.icon.clone(),
            name: five.name.clone(),
            detail: Some(
                std::iter::once(five.pool.short_name())
                    .chain(five.banner.clone())
                    .collect::<Vec<_>>()
                    .join(" · "),
            ),
            pity: five.pity,
            outcome: five.outcome,
            date: five.date.clone(),
        })
        .collect();
    open_pull_list(
        window,
        cx,
        t!("overview-all-fives"),
        t!("overview-all-fives-help", count = lines.len()),
        Rc::new(lines),
    );
}
