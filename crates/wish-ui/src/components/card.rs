//! The surface every section sits on, and its title row.

use crate::StyledExt as _;
use gpui::{App, Div, FontWeight, ParentElement as _, SharedString, Styled as _, div};
use herogpui::theme::ActiveTheme as _;

/// A surface on the page: cards, panels, chart frames. White on the grey page
/// (a lighter grey on the dark one), edged by a hairline ring and a soft drop
/// rather than a border, as HeroUI's cards.
pub fn card(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .v_flex()
        .rounded(crate::theme::surface_radius(cx))
        .bg(theme.colors.surface.background)
        .text_color(theme.colors.surface.foreground)
        .shadow(crate::theme::surface_shadow(cx))
}

/// A card's title row: a semibold title, with room for trailing content
/// (such as a button) added by the caller.
pub fn card_title(title: impl Into<SharedString>, cx: &App) -> Div {
    div().h_flex().gap_2().child(
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(cx.theme().colors.surface.foreground)
            .child(title.into()),
    )
}
