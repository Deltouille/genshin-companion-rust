//! The banners tab: one card per banner, of one major version or all, in
//! the order asked (`banner_model.rs`).

use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, FontWeight, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, Pixels, SharedString, Styled as _, StyledImage as _, Window, div, img,
    prelude::FluentBuilder as _, rems,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::data::Banner;
use wish_core::engine::Pull;
use wish_core::model::Rarity;
use wish_ui::StyledExt as _;

use super::banner_model;
use crate::app::images::Images;
use wish_ui::ScrollExt as _;
use wish_ui::{PullLine, badge, button, card, item_tile, open_pull_list, outcome_badge, picker};
use wish_ui::{format, theme};

/// A banner card is never narrower: room for its figures side by side.
pub(super) const BANNER_CARD_REMS: f32 = 22.;
/// At most this many banner cards a row.
pub(super) const BANNER_COLUMNS: u16 = 4;
/// The 5★ a banner card lists; "+ 2 more" opens the others.
const CARD_FIVES: usize = 3;

/// A 5★ as a line of the dialogs.
fn pull_line(pull: &Pull, images: &Images, detail: Option<String>) -> PullLine {
    PullLine {
        rarity: pull.wish.rarity,
        icon: images.item(&pull.wish),
        name: wish_core::i18n::item_name(&pull.wish.name).to_owned(),
        detail,
        pity: pull.pity.unwrap_or(0),
        outcome: pull.rate_up.map(|rate_up| rate_up.outcome()),
        date: format::date(&pull.wish.time.naive()),
    }
}

/// One banner, as a card of the grid: its art, name and dates (and "Open
/// now" while it is), its wishes and 5★ large, its primogems and 4★ under
/// them, then its first 5★, one a line, and "+ 2 more" for the others.
pub(super) fn banner_card(
    banner: &Banner,
    pulls: &[Pull],
    images: &Images,
    card_width: Pixels,
    open: bool,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let muted = theme.colors.muted;
    // Twice as wide as high, across the card inside its padding. Set, not
    // left to the ratio: in a column the picture's own height would win.
    let art_width = card_width - window.rem_size() * 1.5;
    let art_height = art_width / 2.;
    let total = pulls.len() as u32;
    let count = |rarity| pulls.iter().filter(|p| p.wish.rarity == rarity).count() as u32;
    let dates = format!(
        "{} – {}",
        format::date(&banner.start.naive()),
        format::date(&banner.end.naive())
    );
    // The art across the card, inset: its own corners, since clipping is
    // rectangular.
    let art = match images.banner(banner) {
        Some(path) => img(path)
            .w(art_width)
            .h(art_height)
            // `img` would otherwise keep the picture's own ratio.
            .aspect_ratio(2.)
            .object_fit(ObjectFit::Cover)
            .rounded(theme.layout.field_radius)
            .into_any_element(),
        None => div()
            .w(art_width)
            .h(art_height)
            .rounded(theme.layout.field_radius)
            .bg(theme.colors.default.color)
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .text_color(muted)
            .child(banner.short_name.clone())
            .into_any_element(),
    };
    let gold = theme::rarity(Rarity::Five, cx);
    let fives: Vec<&Pull> = pulls
        .iter()
        .filter(|p| p.wish.rarity == Rarity::Five)
        .collect();
    let line = |pull: &Pull| {
        div()
            .h_flex()
            .gap_2()
            .child(item_tile(
                pull.wish.rarity,
                images.item(&pull.wish),
                rems(1.75),
                cx,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gold)
                    .child(wish_core::i18n::item_name(&pull.wish.name).to_owned()),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(pull.pity.unwrap_or(0).to_string()),
            )
            .children(pull.rate_up.map(|r| outcome_badge(r.outcome(), cx)))
    };
    // The others, in a dialog: every 5★ of the banner, in the order wished.
    let more = (fives.len() > CARD_FIVES).then(|| {
        let lines = Rc::new(
            fives
                .iter()
                .map(|pull| pull_line(pull, images, None))
                .collect::<Vec<_>>(),
        );
        let title = banner.name.clone();
        button(SharedString::from(format!("more-{}", banner.id())))
            .label(t!("history-more-fives", count = fives.len() - CARD_FIVES))
            .small()
            .quiet(cx)
            .on_click(move |_, window, cx| {
                open_pull_list(
                    window,
                    cx,
                    title.clone(),
                    t!("history-banner-fives", count = lines.len()),
                    lines.clone(),
                )
            })
    });
    let list = div()
        .v_flex()
        .gap_1p5()
        .pt_3()
        .border_t_1()
        .border_color(theme.colors.border)
        .children(fives.iter().take(CARD_FIVES).map(|pull| line(pull)))
        .children(more.map(|more| div().h_flex().child(more)))
        .when(fives.is_empty(), |this| {
            this.child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(t!("history-no-five-on-banner")),
            )
        });

    // The wishes and the 5★ first; what they cost and the 4★ under them.
    let figures = div()
        .v_flex()
        .gap_0p5()
        .child(
            div()
                .h_flex()
                .gap_3()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(
                    div()
                        .flex_1()
                        .child(t!("history-wish-count", count = total)),
                )
                // Gold for 5★ pulled; none in the muted colour.
                .child(
                    div()
                        .text_color(if count(Rarity::Five) > 0 { gold } else { muted })
                        .child(t!("history-five-count", count = count(Rarity::Five))),
                ),
        )
        .child(div().text_sm().text_color(muted).child(t!(
            "history-banner-secondary",
            primogems = format::primogems(total),
            four = count(Rarity::Four)
        )));

    let title = div()
        .h_flex()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_weight(FontWeight::SEMIBOLD)
                .truncate()
                .child(banner.name.clone()),
        )
        .when(open, |this| {
            this.child(badge(
                t!("history-open-now"),
                theme::soft(theme.colors.accent.color),
                cx,
            ))
        })
        .when_some(banner.version.clone(), |this, version| {
            this.child(div().text_sm().text_color(muted).child(version))
        });

    card(cx)
        .id(SharedString::from(format!("banner-{}", banner.id())))
        .gap_3()
        .p_3()
        .child(art)
        .child(
            div()
                .v_flex()
                .gap_3()
                .px_1()
                .pb_1()
                .child(
                    div()
                        .v_flex()
                        .gap_0p5()
                        .child(title)
                        .child(div().text_sm().text_color(muted).child(dates)),
                )
                .child(figures)
                .child(list),
        )
        .into_any_element()
}

impl super::HistoryView {
    pub(super) fn render_banners(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = &self.shown else {
            return div().into_any_element();
        };
        let Some(pool) = shown.analysis.pool(shown.pool) else {
            return div().into_any_element();
        };
        let banners = shown.data.banners.for_pool(shown.pool);
        // As many cards a row as fit, a rem apart, as in the planner.
        let content = crate::shell::content_width(window, cx);
        let room = content / window.rem_size();
        let columns =
            (((room + 1.) / (BANNER_CARD_REMS + 1.)).floor() as u16).clamp(1, BANNER_COLUMNS);
        let gaps = window.rem_size() * (f32::from(columns) - 1.);
        let card_width = (content - gaps) / f32::from(columns);
        let only = self
            .banner_version
            .read(cx)
            .selected_value()
            .copied()
            .flatten();
        let sort = self
            .banner_sort
            .read(cx)
            .selected_value()
            .copied()
            .unwrap_or_default();
        let now = chrono::Utc::now();
        let cards: Vec<AnyElement> = banner_model::banners_shown(pool, banners, only, sort)
            .into_iter()
            .map(|range| {
                let banner = &banners[range.banner];
                banner_card(
                    banner,
                    &pool.pulls[range.pulls.clone()],
                    &shown.images,
                    card_width,
                    wish_core::engine::banner_open(banner, shown.server, now),
                    window,
                    cx,
                )
            })
            .collect();

        // The cards' own bar: which version, in what order.
        let several_versions = self.banner_version.read(cx).len() > 2;
        let bar = div()
            .h_flex()
            .flex_wrap()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("history-banners-title", count = cards.len())),
            )
            .when(several_versions, |this| {
                this.child(
                    div().w(rems(12.)).child(
                        picker("banner-version", &self.banner_version)
                            .accessibility_label(t!("history-banner-version"))
                            .menu_width(rems(12.)),
                    ),
                )
            })
            .child(
                div().w(rems(13.)).child(
                    picker("banner-sort", &self.banner_sort)
                        .accessibility_label(t!("history-banner-order"))
                        .menu_width(rems(13.)),
                ),
            );
        div()
            .id("banner-list")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                div()
                    .v_flex()
                    .gap_4()
                    .px_6()
                    .py_5()
                    .child(bar)
                    .child(div().grid().grid_cols(columns).gap_4().children(cards)),
            )
            .into_any_element()
    }
}
