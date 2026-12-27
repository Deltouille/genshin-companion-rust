//! The figures tab: the banner type in figures (`summary.rs`) beside its 5★
//! history, filtered by how the 50/50 went, ordered, with its lowest and
//! highest pity and its 50/50 runs (`banner_model.rs`).

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, rems,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::engine::PoolAnalysis;
use wish_core::model::Rarity;
use wish_ui::StyledExt as _;

use super::banner_model::{self, FiveFilter};
use super::summary::{SUMMARY_REMS, summary_card};
use crate::app::images::Images;
use wish_ui::ScrollExt as _;
use wish_ui::{
    Segmented, card, card_title, item_tile, outcome_badge, picker, pity_bar, stat_label,
};
use wish_ui::{format, theme};

/// The side of an item tile in the 5★ history, in rem: big enough to tell
/// the items apart at a glance.
const FIVE_TILE_REMS: f32 = 2.5;

/// The narrowest the 5★ history may be beside the figures, in rem: its
/// name, a bar worth reading, the pity, the outcome and the date.
const HISTORY_MIN_REMS: f32 = 36.;

impl super::HistoryView {
    /// The tab: the figures beside the 5★ history, or above it when the
    /// page leaves the history too little room. The page scrolls.
    pub(super) fn render_stats(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = &self.shown else {
            return div().into_any_element();
        };
        let Some(pool) = shown.analysis.pool(shown.pool) else {
            return div().into_any_element();
        };
        let room = crate::shell::content_width(window, cx) / window.rem_size();
        let summary = div().flex_none().w(rems(SUMMARY_REMS)).child(summary_card(
            pool,
            shown.images.primogem(),
            cx,
        ));
        let history = self.render_five_history(pool, &shown.images, cx);
        let content = if room >= SUMMARY_REMS + 1. + HISTORY_MIN_REMS {
            div()
                .h_flex()
                .items_start()
                .gap_4()
                .child(summary)
                .children(history.map(|history| div().flex_1().min_w_0().child(history)))
        } else {
            div()
                .v_flex()
                .gap_4()
                .child(summary.w_full())
                .children(history)
        };
        div()
            .id("stats")
            .size_full()
            .overflow_y_scrollbar()
            .child(div().px_6().py_5().child(content))
            .into_any_element()
    }

    /// Every 5★ of the pool the filter keeps, in the order asked, each with
    /// its pity on a thin bar out of the hard pity, marked at soft pity; above
    /// them the filter (where the banner has a 50/50), the order, and the
    /// history at a glance. `None` before the first 5★.
    fn render_five_history(
        &self,
        pool: &PoolAnalysis,
        images: &Images,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let glance = banner_model::five_summary(pool)?;
        let sort = self
            .five_sort
            .read(cx)
            .selected_value()
            .copied()
            .unwrap_or_default();
        let fives = banner_model::fives(pool, self.five_filter, sort);
        let theme = cx.theme();
        let muted = theme.colors.muted;
        let gold = theme::rarity(Rarity::Five, cx);
        let (hard, soft) = (pool.pool.hard_pity_five(), pool.pool.soft_pity_five());

        let filter = pool.pool.has_rate_up().then(|| {
            FiveFilter::ALL
                .iter()
                .fold(Segmented::new("five-filter"), |filter, option| {
                    filter.option(option.label())
                })
                .selected(
                    FiveFilter::ALL
                        .iter()
                        .position(|f| *f == self.five_filter)
                        .unwrap_or(0),
                )
                .on_select(cx.listener(|this, ix: &usize, _, cx| {
                    if let Some(filter) = FiveFilter::ALL.get(*ix) {
                        this.five_filter = *filter;
                        cx.notify();
                    }
                }))
        });
        let controls = div()
            .h_flex()
            .flex_wrap()
            .gap_3()
            .children(filter)
            .child(div().flex_1())
            .child(
                div().w(rems(13.)).child(
                    picker("five-sort", &self.five_sort)
                        .accessibility_label(t!("history-five-order"))
                        .menu_width(rems(13.)),
                ),
            );

        // The history at a glance.
        let fact = |label: String, value: String| {
            div()
                .v_flex()
                .gap_0p5()
                .child(stat_label(label, cx))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(value))
        };
        let odds = format::rate_up_odds(pool.pool);
        let facts = div()
            .h_flex()
            .flex_wrap()
            .gap_x_8()
            .gap_y_2()
            .child(fact(t!("history-lowest-pity"), glance.lowest.to_string()))
            .child(fact(t!("history-highest-pity"), glance.highest.to_string()))
            .children(glance.streaks.map(|(now, best)| {
                div()
                    .h_flex()
                    .gap_8()
                    .child(fact(t!("history-win-streak", odds = odds), now.to_string()))
                    .child(fact(
                        t!("history-win-record", odds = odds),
                        best.to_string(),
                    ))
            }));

        let rows = fives.iter().map(|pull| {
            let pity = pull.pity.unwrap_or(0);
            div()
                .id(SharedString::from(format!("five-{}", pull.wish.id)))
                .h_flex()
                .gap_3()
                .py_1()
                .child(item_tile(
                    pull.wish.rarity,
                    images.item(&pull.wish),
                    rems(FIVE_TILE_REMS),
                    cx,
                ))
                .child(
                    div()
                        .w_48()
                        .flex_shrink_0()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gold)
                        .child(wish_core::i18n::item_name(&pull.wish.name).to_owned()),
                )
                .child(div().flex_1().child(pity_bar(
                    SharedString::from(format!("five-bar-{}", pull.wish.id)),
                    pity,
                    hard,
                    soft,
                    gold,
                    cx,
                )))
                .child(
                    div()
                        .w_8()
                        .flex_shrink_0()
                        .text_right()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(pity.to_string()),
                )
                .child(
                    div()
                        .w_24()
                        .flex_shrink_0()
                        .h_flex()
                        .children(pull.rate_up.map(|r| outcome_badge(r.outcome(), cx))),
                )
                .child(
                    div()
                        .w_24()
                        .flex_shrink_0()
                        .text_sm()
                        .text_color(muted)
                        .child(format::date(&pull.wish.time.naive())),
                )
        });
        let none = fives.is_empty().then(|| {
            div()
                .py_2()
                .text_sm()
                .text_color(muted)
                .child(t!("history-five-none-match"))
        });
        Some(
            card(cx)
                .gap_3()
                .p_4()
                .child(
                    card_title(t!("history-five-history"), cx)
                        .child(stat_label(t!("history-pity-out-of", cap = hard), cx)),
                )
                .child(controls)
                .child(facts)
                .child(
                    div()
                        .v_flex()
                        .gap_1()
                        .pt_2()
                        .border_t_1()
                        .border_color(theme.colors.border)
                        .children(rows)
                        .children(none),
                )
                .into_any_element(),
        )
    }
}
