//! The chart of wishes per month, all banner types together, over the last
//! six months, the last year or the whole history.

use std::rc::Rc;

use gpui::{App, Div, IntoElement, ParentElement as _, SharedString, Styled as _, Window, div};
use herogpui::theme::ActiveTheme as _;
use wish_core::model::Rarity;
use wish_core::stats::MonthStats;
use wish_ui::chart::AreaChart;

use wish_ui::{Segmented, card, card_title, format, legend, theme};

/// How far back the chart of wishes per month goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MonthlyPeriod {
    /// The last six months, this one included.
    HalfYear,
    /// The last twelve.
    Year,
    /// From the first wish to the last.
    #[default]
    All,
}

impl MonthlyPeriod {
    pub const ALL: [MonthlyPeriod; 3] = [Self::HalfYear, Self::Year, Self::All];

    fn label(self) -> String {
        match self {
            Self::HalfYear => t!("overview-period-half-year"),
            Self::Year => t!("overview-period-year"),
            Self::All => t!("overview-period-all"),
        }
    }

    /// How many months back it goes, this one included; `None` for all.
    fn months(self) -> Option<u32> {
        match self {
            Self::HalfYear => Some(6),
            Self::Year => Some(12),
            Self::All => None,
        }
    }
}

/// Called with the period the player picked.
pub(crate) type PeriodHandler = Rc<dyn Fn(MonthlyPeriod, &mut Window, &mut App)>;

/// The months the chart shows, oldest first, a month without wishes at zero
/// (so the time axis stays honest): from the first wish to the last, or the
/// period's last months up to `today`'s (or the last wish's, should a wish
/// come from a later month than the clock says).
fn months_shown(
    months: &[MonthStats],
    period: MonthlyPeriod,
    today: (i32, u32),
) -> Vec<MonthStats> {
    let (Some(first), Some(last)) = (months.first(), months.last()) else {
        return Vec::new();
    };
    let next = |(year, month): (i32, u32)| {
        if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        }
    };
    let back = |(year, month): (i32, u32), count: u32| {
        // Months since year 0, so that going back crosses years.
        let index = i64::from(year) * 12 + i64::from(month) - 1 - i64::from(count);
        (
            i32::try_from(index.div_euclid(12)).unwrap_or(year),
            u32::try_from(index.rem_euclid(12)).unwrap_or(0) + 1,
        )
    };
    let (start, end) = match period.months() {
        None => ((first.year, first.month), (last.year, last.month)),
        Some(count) => {
            let end = today.max((last.year, last.month));
            (back(end, count - 1), end)
        }
    };
    let by_month: std::collections::HashMap<(i32, u32), MonthStats> =
        months.iter().map(|m| ((m.year, m.month), *m)).collect();
    let mut series = Vec::new();
    let mut at = start;
    while at <= end {
        let (year, month) = at;
        series.push(by_month.get(&at).copied().unwrap_or(MonthStats {
            year,
            month,
            total: 0,
            five: 0,
            four: 0,
        }));
        at = next(at);
    }
    series
}

/// Wishes per month as paimon.moe draws them: the wishes, the 4★ and the 5★
/// as overlaid areas on one axis (they count the same thing, so the 5★ hug
/// the bottom, which is the truth), over the `period` the card's switch
/// picks (`on_period`).
pub(super) fn monthly_chart(
    months: &[MonthStats],
    period: MonthlyPeriod,
    on_period: &PeriodHandler,
    cx: &App,
) -> impl IntoElement {
    let today = chrono::Local::now().date_naive();
    let series = months_shown(
        months,
        period,
        (
            chrono::Datelike::year(&today),
            chrono::Datelike::month(&today),
        ),
    );
    // The card's head: its title and the periods.
    let frame =
        |cx: &App| -> Div {
            card(cx).h_full().gap_3().p_4().child(
                card_title(t!("overview-per-month"), cx).child(period_switch(period, on_period)),
            )
        };
    let said = |text: String, cx: &App| {
        frame(cx)
            .child(div().text_color(cx.theme().colors.muted).child(text))
            .into_any_element()
    };

    if series.iter().all(|m| m.total == 0) {
        return said(t!("overview-no-wishes-in-period"), cx);
    }
    // An area needs two points: a single month is said in words.
    if let [only] = series.as_slice() {
        let date = chrono::NaiveDate::from_ymd_opt(only.year, only.month, 1)
            .map(|d| format::month_year(&d))
            .unwrap_or_else(|| only.label());
        return said(
            t!(
                "overview-one-month",
                count = only.total,
                month = date,
                four = only.four,
                five = only.five
            ),
            cx,
        );
    }

    // `rarity_chart`'s colours pass the dataviz validator together, against
    // the card surface of both themes. Fills are the stroke at low opacity,
    // so the areas behind stay visible.
    let wishes = theme::rarity_chart(Rarity::Three, cx);
    let four = theme::rarity_chart(Rarity::Four, cx);
    let five = theme::rarity_chart(Rarity::Five, cx);
    // Month labels need about 5 rem each; at most 7 keep them apart.
    let ticks = series.len().min(7);
    let most = series.iter().map(|m| m.total).max().unwrap_or(0);
    let (top, y_ticks) = wish_ui::axis::round_axis(most, 6);
    let chart = AreaChart::new(series)
        .appear(false)
        .linear()
        .x(|m: &MonthStats| SharedString::from(m.label()))
        .x_tick_count(ticks)
        .y_axis(true)
        .y_domain(0.0, f64::from(top))
        // No headroom above the top, or the ticks would leave the round steps.
        .y_padding(0.0, 0.0)
        .y_tick_count(y_ticks)
        .y_tick_format(|v| format!("{v:.0}"))
        .y(|m: &MonthStats| f64::from(m.total))
        .stroke(wishes)
        .fill(wishes.opacity(0.3))
        .name(t!("overview-wishes"))
        .y(|m: &MonthStats| f64::from(m.four))
        .stroke(four)
        .fill(four.opacity(0.35))
        .name("4★")
        .y(|m: &MonthStats| f64::from(m.five))
        .stroke(five)
        .fill(five.opacity(0.4))
        .name("5★")
        .tooltip_title(|m: &MonthStats| {
            chrono::NaiveDate::from_ymd_opt(m.year, m.month, 1)
                .map(|d| format::month_year(&d))
                .unwrap_or_else(|| m.label())
                .into()
        })
        .tooltip_value(|m: &MonthStats, series, value| {
            let count = format::count(value as u64);
            if series == 0 {
                t!(
                    "overview-month-wishes",
                    count = count,
                    primogems = format::primogems(m.total)
                )
                .into()
            } else {
                count.into()
            }
        });

    frame(cx)
        .child(legend(
            [
                (wishes, t!("overview-wishes").into()),
                (four, "4★".into()),
                (five, "5★".into()),
            ],
            cx,
        ))
        .child(div().flex_1().min_h_0().child(chart))
        .into_any_element()
}

/// The switch between the periods, in the card's head.
fn period_switch(period: MonthlyPeriod, on_period: &PeriodHandler) -> Segmented {
    let on_period = on_period.clone();
    MonthlyPeriod::ALL
        .iter()
        .fold(Segmented::new("monthly-period"), |switch, period| {
            switch.option(period.label())
        })
        .selected(
            MonthlyPeriod::ALL
                .iter()
                .position(|p| *p == period)
                .unwrap_or(2),
        )
        .on_select(move |ix, window, cx| {
            if let Some(period) = MonthlyPeriod::ALL.get(*ix) {
                on_period(*period, window, cx);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn month(year: i32, month: u32, total: u32) -> MonthStats {
        MonthStats {
            year,
            month,
            total,
            five: 0,
            four: 0,
        }
    }

    fn shown(
        months: &[MonthStats],
        period: MonthlyPeriod,
        today: (i32, u32),
    ) -> Vec<(i32, u32, u32)> {
        months_shown(months, period, today)
            .into_iter()
            .map(|m| (m.year, m.month, m.total))
            .collect()
    }

    #[test]
    fn all_goes_from_the_first_wish_to_the_last_with_empty_months_at_zero() {
        let months = [month(2024, 11, 5), month(2025, 2, 7)];
        assert_eq!(
            shown(&months, MonthlyPeriod::All, (2026, 12)),
            [(2024, 11, 5), (2024, 12, 0), (2025, 1, 0), (2025, 2, 7)]
        );
        assert!(shown(&[], MonthlyPeriod::All, (2026, 12)).is_empty());
    }

    #[test]
    fn a_period_ends_this_month_and_crosses_years() {
        let months = [month(2025, 9, 3), month(2026, 2, 4)];
        assert_eq!(
            shown(&months, MonthlyPeriod::HalfYear, (2026, 3)),
            [
                (2025, 10, 0),
                (2025, 11, 0),
                (2025, 12, 0),
                (2026, 1, 0),
                (2026, 2, 4),
                (2026, 3, 0)
            ]
        );
        let year = shown(&months, MonthlyPeriod::Year, (2026, 3));
        assert_eq!(
            (year.len(), year[0], year[5]),
            (12, (2025, 4, 0), (2025, 9, 3))
        );
        // A wish of a month the clock hasn't reached ends the period there.
        assert_eq!(
            shown(&months, MonthlyPeriod::HalfYear, (2026, 1)).last(),
            Some(&(2026, 2, 4))
        );
    }
}
