//! One banner type's card: where pity stands, then a few figures. The
//! banner type in detail (its table, every 5★) is on its history page's
//! figures tab, which the card's chevron opens.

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

use wish_ui::pool_icon;
use wish_ui::{badge, big_number, card, icon_button, pity_gauge};
use wish_ui::{format, theme};

/// The narrowest a card may be, in rem: four of them side by side on a
/// 1280 px window with the sidebar open.
pub(super) const POOL_CARD_REMS: f32 = 14.5;

/// One banner type: its name and latest banner; 5★ pity out of the hard
/// pity, on a gauge marking soft pity, with the odds of the next one; 4★
/// pity on a line; then its 5★ and their average pity, its 50/50 record and
/// its latest 5★; then its wishes and what they cost.
pub(super) fn pool_card(
    pool: &PoolAnalysis,
    data: Option<&GameData>,
    primogem: Option<ImageSource>,
    on_details: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let muted = theme.colors.muted;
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
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .child(pool.pool.display_name()),
                )
                .children(
                    latest.map(|banner| div().text_sm().text_color(muted).truncate().child(banner)),
                ),
        )
        .child(
            icon_button(
                SharedString::from(format!("details-{}", pool.pool)),
                IconName::ChevronRight,
                t!("overview-details", pool = pool.pool.display_name()),
            )
            .quiet(cx)
            .on_click(on_details),
        );

    // 5★ pity: the number large, out of the hard pity, with the odds of the
    // next 5★ (a badge, where the banner has a 50/50).
    let hard = pool.pool.hard_pity_five();
    let five_odds = pool.guarantee.map(|g| {
        if g.five {
            badge(t!("overview-guaranteed"), theme::soft(gold), cx)
        } else {
            badge(
                format::next_rate_up(pool.pool, false),
                // The grey fill: the card under it is the surfaces' colour.
                (muted, theme.colors.default.color),
                cx,
            )
        }
    });
    let five = div()
        .v_flex()
        .gap_2()
        .child(
            div()
                .h_flex()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("overview-five-pity")),
                )
                .children(five_odds),
        )
        .child(
            div()
                .h_flex()
                .items_end()
                .gap_1p5()
                .child(big_number(pity5.to_string(), gold))
                .child(
                    div()
                        .pb_1()
                        .text_color(muted)
                        .child(t!("overview-out-of", cap = hard)),
                ),
        )
        .child(pity_gauge(
            SharedString::from(format!("gauge-{}", pool.pool)),
            pity5,
            hard,
            pool.pool.soft_pity_five(),
            gold,
            cx,
        ));

    // 4★ pity on one line; the badge only when the next 4★ is a rate-up for
    // sure (the 50/50 of a 4★ matters less than of a 5★).
    let four = div()
        .h_flex()
        .gap_2()
        .text_sm()
        .child(div().text_color(muted).child(t!("overview-four-pity")))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(purple)
                .child(t!(
                    "overview-pity-of",
                    pity = pity4,
                    cap = pool.pool.hard_pity_four()
                )),
        )
        .children(
            pool.guarantee
                .filter(|g| g.four)
                .map(|_| badge(t!("overview-guaranteed"), theme::soft(purple), cx)),
        );

    let pity =
        div()
            .v_flex()
            .gap_3()
            .child(five)
            .child(four)
            .children(notes(pool).into_iter().map(|note| {
                // The icon carries the warning colour; the text keeps full
                // contrast and says what is wrong.
                div()
                    .h_flex()
                    .gap_2()
                    .text_sm()
                    .child(
                        Icon::new(IconName::TriangleAlert)
                            .small()
                            .text_color(theme.colors.warning.color),
                    )
                    .child(div().flex_1().min_w_0().child(note))
            }));

    // A few figures, each a label and its value.
    let fact = |label: String, value: String| {
        div()
            .h_flex()
            .items_start()
            .gap_3()
            .text_sm()
            .child(div().w_16().flex_none().text_color(muted).child(label))
            // Wrapped rather than cut: a weapon's name can be long.
            .child(div().flex_1().min_w_0().child(value))
    };
    let fives = pool.stats.five;
    let five_summary = match fives.average_pity() {
        Some(average) => t!(
            "overview-five-summary",
            count = fives.count,
            pity = format::number(average)
        ),
        None => t!("overview-none-yet"),
    };
    // The 50/50 record, where the banner has one: a guaranteed 5★ was no
    // 50/50.
    let record = pool.pool.has_rate_up().then(|| match pool.stats.rate_five {
        Some(rate) if rate.won + rate.lost > 0 => {
            t!("overview-won-lost", won = rate.won, lost = rate.lost)
        }
        _ => t!("overview-none-yet"),
    });
    let last_five = pool
        .pulls
        .iter()
        .rev()
        .find(|pull| pull.wish.rarity == Rarity::Five)
        .map(|pull| {
            t!(
                "overview-latest-five",
                name = wish_core::i18n::item_name(&pull.wish.name),
                pity = pull.pity.unwrap_or(0)
            )
        });
    let facts = div()
        .v_flex()
        .gap_1p5()
        .pt_3()
        .border_t_1()
        .border_color(theme.colors.border)
        .child(fact("5★".to_owned(), five_summary))
        .children(record.map(|record| fact(format::rate_up_odds(pool.pool).to_owned(), record)))
        .children(last_five.map(|last| fact(t!("overview-latest"), last)));

    // The wishes and what they cost, at the foot of the card: the cards of a
    // row stretch to the tallest, so their feet line up.
    let wishes = div()
        .h_flex()
        .flex_wrap()
        .gap_x_3()
        .gap_y_1()
        .pt_3()
        .border_t_1()
        .border_color(theme.colors.border)
        .text_sm()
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
                .text_color(muted)
                .children(primogem.map(|primogem| img(primogem).size_4()))
                .child(t!("overview-primogems", count = format::primogems(total))),
        );

    card(cx)
        .p_4()
        .gap_4()
        .child(header)
        .child(pity)
        .child(facts)
        .child(div().flex_1())
        .child(wishes)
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
