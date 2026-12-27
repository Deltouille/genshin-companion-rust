//! A list of wished items in a dialog, one a line: every 5★ of an account
//! (the overview's "See all"), every 5★ of a banner (its card's "+ 2 more").

use std::rc::Rc;

use gpui::{
    App, FontWeight, ImageSource, InteractiveElement as _, ParentElement as _, SharedString,
    Styled as _, Window, div, rems,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::engine::RateUpOutcome;
use wish_core::model::Rarity;

use super::{dialog_close_footer, item_tile, open_dialog, outcome_badge};
use crate::ScrollExt as _;
use crate::StyledExt as _;

/// One line of the list.
#[derive(Clone)]
pub struct PullLine {
    pub rarity: Rarity,
    pub icon: Option<ImageSource>,
    pub name: String,
    /// Under the name, muted: its banner type, its banner.
    pub detail: Option<String>,
    pub pity: u32,
    /// How its 50/50 went, where the banner has one.
    pub outcome: Option<RateUpOutcome>,
    pub date: String,
}

/// Opens the dialog: `title`, a line under it, then `lines` in the order
/// given, scrolling past twenty-eight rem.
pub fn open_pull_list(
    window: &mut Window,
    cx: &mut App,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    lines: Rc<Vec<PullLine>>,
) {
    let (title, description) = (title.into(), description.into());
    open_dialog(window, cx, move |dialog, window, cx| {
        let muted = cx.theme().colors.muted;
        let rows = lines.iter().map(|line| {
            div()
                .h_flex()
                .gap_3()
                .py_1()
                .text_sm()
                .child(item_tile(line.rarity, line.icon.clone(), rems(2.25), cx))
                .child(
                    div()
                        .v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate()
                                .child(line.name.clone()),
                        )
                        .children(line.detail.clone().map(|detail| {
                            div().text_xs().text_color(muted).truncate().child(detail)
                        })),
                )
                .child(
                    div()
                        .w_20()
                        .flex_none()
                        .text_right()
                        .child(t!("ui-pity-at", pity = line.pity)),
                )
                .child(
                    div()
                        .w_24()
                        .flex_none()
                        .h_flex()
                        .justify_end()
                        .children(line.outcome.map(|outcome| outcome_badge(outcome, cx))),
                )
                .child(
                    div()
                        .w_24()
                        .flex_none()
                        .text_right()
                        .text_color(muted)
                        .child(line.date.clone()),
                )
        });
        dialog
            .title(title.clone())
            .description(description.clone())
            .w(window.rem_size() * 44.)
            .child(
                div()
                    .id("pull-list")
                    .max_h(rems(28.))
                    .overflow_y_scrollbar()
                    .child(div().v_flex().pr_3().children(rows)),
            )
            .footer(dialog_close_footer(t!("ui-close")))
    });
}
