//! The "Still needed" card, on top of the plan: what the whole plan lacks
//! once the inventory (and the Battle Pass's rewards still to come, when they
//! count) is shared out, by kind, and the resin farming it takes; with the
//! switches that leave out what the bag covers and that craft from the tiers
//! below.

use std::rc::Rc;

use gpui::{App, IntoElement, ParentElement as _, RenderOnce, Styled as _, Window, div};
use herogpui::theme::ActiveTheme as _;
use wish_ui::StyledExt as _;
use wish_ui::{Switch, card, card_title};

use super::super::model::PlannerModel;
use super::super::resin;
use super::materials::grouped;
use super::{Actions, Look};

#[derive(IntoElement)]
pub(in super::super) struct StillNeeded {
    pub model: Rc<PlannerModel>,
    pub look: Look,
    pub actions: Actions,
}

impl RenderOnce for StillNeeded {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = self.model.entries.len();
        let paused = self.model.entries.iter().filter(|e| e.paused).count();
        let count = if paused > 0 {
            t!("planner-entries-paused", count = entries, paused = paused)
        } else {
            t!("planner-entries", count = entries)
        };
        let (missing_only, crafting) = (
            self.actions.missing_only.clone(),
            self.actions.crafting.clone(),
        );
        let switches = div()
            .h_flex()
            .flex_wrap()
            .gap_x_6()
            .gap_y_2()
            .text_sm()
            .child(
                Switch::new("missing-only")
                    .checked(self.look.missing_only)
                    .label(t!("planner-missing-only"))
                    .on_change(move |on, window, cx| missing_only(*on, window, cx)),
            )
            .child(
                Switch::new("crafting")
                    .checked(self.look.crafting)
                    .label(t!("planner-crafting"))
                    .on_change(move |on, window, cx| crafting(*on, window, cx)),
            );
        card(cx)
            .p_4()
            .gap_3()
            .child(
                card_title(t!("planner-still-needed"), cx).child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().colors.muted)
                        .child(count),
                ),
            )
            .child(switches)
            .child(grouped(
                "total",
                &self.model.total,
                &self.look,
                &self.actions,
                cx,
            ))
            .child(resin::plan_resin(
                &self.model.resin,
                &self.look.resin,
                &self.look.images,
                self.actions.resin_options.clone(),
                cx,
            ))
    }
}
