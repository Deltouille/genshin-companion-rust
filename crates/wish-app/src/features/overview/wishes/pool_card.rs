//! One banner type's card: where pity stands, as paimon.moe's wish counter
//! draws it, then the banner type in detail (`details.rs`), so everything
//! about one banner type is in one place.

use wish_ui::StyledExt as _;

use gpui::{
    App, ClickEvent, Div, FontWeight, ImageSource, ParentElement as _, SharedString, Styled as _,
    Window, div, img,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::data::GameData;
use wish_core::engine::{Counters, PoolAnalysis};
use wish_core::model::Rarity;
use wish_ui::{Icon, IconName};

use super::details::{five_star_pills, stats_table};
use wish_ui::pool_icon;
use wish_ui::{badge, big_number, card, icon_button, stat_tile};
use wish_ui::{format, theme};

/// The narrowest a card may be, in rem: the table's three columns and its
/// longest label ("Won 50/50") side by side.
pub(super) const POOL_CARD_REMS: f32 = 19.;

/// One banner type: its name and latest banner, 5★ and 4★ pity in large
/// numbers with the odds of the next one, then its wishes, the 5★ and 4★
/// with their shares and average pity, and every 5★ with its pity.
pub(super) fn pool_card(
    pool: &PoolAnalysis,
    data: Option<&GameData>,
    primogem: Option<ImageSource>,
    on_history: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let Counters {
        total,
        pity5,
        pity4,
    } = pool.counters;
    let gold = theme::rarity(Rarity::Five, cx);
    let purple = theme::rarity(Rarity::Four, cx);

    // The latest banner of the type, with its version when known.
    let latest = data.and_then(|data| {
        let range = pool.banners.last()?;
        let banner = data.banners.for_pool(pool.pool).get(range.banner)?;
        Some(match &banner.version {
            Some(version) => format!("{} · {version}", banner.name),
            None => banner.name.clone(),
        })
    });

    // The odds of the next item of a rarity, as a badge on its tile.
    let odds = |guaranteed: bool, color| {
        let text = format::next_rate_up(pool.pool, guaranteed);
        if guaranteed {
            badge(t!("overview-guaranteed"), theme::soft(color), cx)
        } else {
            badge(
                text,
                (theme.colors.muted, theme.colors.surface.background),
                cx,
            )
        }
    };
    // The odds of the next item sit by its label, leaving the right side
    // to the number.
    let pity_label =
        |label: String, odds: Option<Div>| div().h_flex().gap_2().child(label).children(odds);

    let header = div()
        .h_flex()
        .gap_3()
        .child(
            Icon::new(pool_icon(pool.pool))
                .size_5()
                .text_color(theme.colors.accent.color),
        )
        .child(
            div()
                .v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .child(pool.pool.display_name()),
                )
                .children(latest.map(|banner| {
                    div()
                        .text_sm()
                        .text_color(theme.colors.muted)
                        .truncate()
                        .child(banner)
                })),
        )
        .child(
            icon_button(
                SharedString::from(format!("history-{}", pool.pool)),
                IconName::ChevronRight,
                t!("overview-history", pool = pool.pool.display_name()),
            )
            .quiet(cx)
            .on_click(on_history),
        );

    let pity = div()
        .v_flex()
        .gap_2()
        .child(stat_tile(
            pity_label(
                t!("overview-five-pity"),
                pool.guarantee.map(|g| odds(g.five, gold)),
            ),
            t!("overview-guaranteed-at", pity = pool.pool.hard_pity_five()),
            big_number(pity5.to_string(), gold),
            cx,
        ))
        .child(stat_tile(
            pity_label(
                t!("overview-four-pity"),
                pool.guarantee.map(|g| odds(g.four, purple)),
            ),
            t!("overview-guaranteed-at", pity = pool.pool.hard_pity_four()),
            big_number(pity4.to_string(), purple),
            cx,
        ))
        .children(notes(pool).into_iter().map(|note| {
            // The icon carries the warning colour; the text keeps full
            // contrast and says what is wrong.
            div()
                .h_flex()
                .gap_2()
                .pt_1()
                .text_sm()
                .child(
                    Icon::new(IconName::TriangleAlert)
                        .small()
                        .text_color(theme.colors.warning.color),
                )
                .child(div().flex_1().min_w_0().child(note))
        }));

    // The wishes the table's shares are of, and what they cost.
    let wishes = div()
        .h_flex()
        .gap_3()
        .child(
            div()
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD)
                .child(t!("overview-wish-count", count = total)),
        )
        .child(
            div()
                .h_flex()
                .gap_1p5()
                .text_sm()
                .text_color(theme.colors.muted)
                .children(primogem.map(|primogem| img(primogem).size_4()))
                .child(t!("overview-primogems", count = format::primogems(total))),
        );

    card(cx)
        .p_4()
        .gap_4()
        .child(header)
        .child(pity)
        .child(
            div()
                .v_flex()
                .gap_2()
                .child(wishes)
                .child(stats_table(pool, cx)),
        )
        .child(five_star_pills(pool, data, cx))
}

/// What may make the numbers wrong, said under the pity.
fn notes(pool: &PoolAnalysis) -> Vec<String> {
    let mut notes = Vec::new();
    if pool.outside_banners > 0 {
        notes.push(t!("overview-outside-banners", count = pool.outside_banners));
    }
    if pool.unknown_items > 0 {
        notes.push(t!("overview-unknown-items", count = pool.unknown_items));
    }
    if pool.manual_counters {
        notes.push(t!("overview-manual-counters"));
    }
    notes
}
