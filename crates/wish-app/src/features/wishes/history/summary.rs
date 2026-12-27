//! The banner type in figures, after paimon.moe's wish summary
//! (`src/routes/wish/_summaryItem.svelte`): the 5★ and 4★ with their share
//! of the wishes and average pity, the 50/50 record, the 4★ split into
//! characters and weapons. On the figures tab, beside the 5★ history: the
//! overview's card keeps only where pity stands.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, ImageSource, IntoElement, ParentElement as _,
    SharedString, Styled as _, div, img,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::engine::PoolAnalysis;
use wish_core::model::Rarity;
use wish_core::stats::{RarityStats, RateStats};
use wish_ui::StyledExt as _;
use wish_ui::{card, card_title, format, theme};

/// The narrowest the card may be, in rem: the table's three columns and its
/// longest label ("Won 50/50") side by side.
pub(super) const SUMMARY_REMS: f32 = 20.;

/// The card: the wishes and what they cost, then the table.
pub(super) fn summary_card(
    pool: &PoolAnalysis,
    primogem: Option<ImageSource>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let total = pool.counters.total;
    let wishes = div()
        .h_flex()
        .flex_wrap()
        .gap_x_3()
        .child(
            div()
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t!("history-wish-count", count = total)),
        )
        .child(
            div()
                .h_flex()
                .gap_1p5()
                .text_sm()
                .text_color(colors.muted)
                .children(primogem.map(|primogem| img(primogem).size_4()))
                .child(t!(
                    "history-primogem-count",
                    count = format::primogems(total)
                )),
        );
    card(cx)
        .gap_3()
        .p_4()
        .child(card_title(t!("history-in-figures"), cx))
        .child(wishes)
        .child(stats_table(pool, cx))
}

/// The table of the 5★ and 4★: count, share of the wishes, average pity.
fn stats_table(pool: &PoolAnalysis, cx: &App) -> Div {
    let colors = &cx.theme().colors;
    let (gold, purple) = (
        theme::rarity(Rarity::Five, cx),
        theme::rarity(Rarity::Four, cx),
    );
    let stats = &pool.stats;
    let total = stats.total;
    let odds = format::rate_up_odds(pool.pool);

    // Shares are of all the pool's wishes, as on paimon.moe.
    let row = |label: &str, nested: bool, stats: RarityStats, color: Hsla| {
        table_row(
            label,
            nested,
            [
                format::count(stats.count),
                format::share(stats.share(total)),
                stats
                    .average_pity()
                    .map_or_else(|| "–".to_owned(), format::number),
            ],
            color,
            cx,
        )
    };
    // The 50/50 record: wins, and the share of the 50/50s played that were
    // won (a guaranteed item is not a 50/50).
    let won = |rate: Option<RateStats>, count: u32, color: Hsla| {
        rate.filter(|_| count > 0).map(|rate| {
            table_row(
                &t!("history-won-odds", odds = odds),
                true,
                [
                    format::count(rate.won),
                    format::share(rate.win_rate().unwrap_or(0.0)),
                    String::new(),
                ],
                color,
                cx,
            )
        })
    };

    let head = |text: String| numeric(text).text_xs().text_color(colors.muted);
    let header = div()
        .h_flex()
        .pb_1()
        .child(div().flex_1())
        .child(head(t!("history-total")).w_12())
        .child(head(t!("history-share")).w_16())
        .child(head(t!("history-average")).w_16());
    let rows = [
        Some(row("5★", false, stats.five, gold)),
        won(stats.rate_five, stats.five.count, gold),
        Some(row("4★", false, stats.four, purple)),
        Some(row(
            &t!("history-character"),
            true,
            stats.four_character,
            purple,
        )),
        Some(row(&t!("history-weapon"), true, stats.four_weapon, purple)),
        won(stats.rate_four, stats.four.count, purple),
    ];

    div()
        .v_flex()
        .child(header)
        .children(rows.into_iter().flatten())
}

/// A row of the table: its label (indented under its rarity when `nested`),
/// then the count, the share and the average pity, in the row's colour.
///
/// A plain grid rather than a table: a card a fifth of the page wide has no
/// room for a table's cell padding.
fn table_row(
    label: &str,
    nested: bool,
    [count, share, pity]: [String; 3],
    color: Hsla,
    cx: &App,
) -> AnyElement {
    div()
        .h_flex()
        .py_1()
        .text_sm()
        .border_t_1()
        .border_color(cx.theme().colors.border)
        .text_color(color)
        .font_weight(FontWeight::SEMIBOLD)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .when(nested, |this| this.pl_4())
                .child(label.to_owned()),
        )
        .child(numeric(count).w_12())
        .child(numeric(share).w_16())
        .child(numeric(pity).w_16())
        .into_any_element()
}

/// A right-aligned cell of the table.
fn numeric(text: impl Into<SharedString>) -> Div {
    div().flex_none().text_right().child(text.into())
}
