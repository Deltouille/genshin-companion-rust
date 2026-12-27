//! The navbar over the page, as HeroUI Pro's AppLayout has one: 64 px high,
//! 24 px in from the sides, the sidebar's toggle (a 32 px ghost button), then
//! where the page is (its breadcrumbs: the feature's icon and name, then the
//! page). It stays while the page scrolls.

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, Styled as _, Window, div,
};
use herogpui::theme::ActiveTheme as _;
use wish_ui::StyledExt as _;
use wish_ui::icon_button;
use wish_ui::{Icon, IconName};

use super::sidebar::{feature_icon, feature_label};
use super::{Page, Shell};
use crate::SIDEBAR_KEYS;

/// The icon of one of the app's own pages, first in its breadcrumbs.
fn page_icon(page: Page) -> Icon {
    match page {
        Page::Imports => Icon::new(wish_ui::IconName::Import),
        Page::Settings => Icon::new(IconName::Settings),
        Page::Credits => Icon::new(IconName::Info),
        _ => Icon::new(IconName::LayoutDashboard),
    }
}

impl Shell {
    pub(super) fn render_navbar(
        &self,
        collapsed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let (muted, current) = (theme.colors.muted, theme.colors.foreground);
        let label = if collapsed {
            t!("app-sidebar-expand", keys = SIDEBAR_KEYS)
        } else {
            t!("app-sidebar-collapse", keys = SIDEBAR_KEYS)
        };
        let toggle = icon_button("sidebar-toggle", Icon::new(IconName::PanelLeft), label)
            .quiet(cx)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)));
        // HeroUI's breadcrumbs: 14 px medium text, the first with its 16 px
        // icon 8 px before it, the last in the text colour, the others muted,
        // 12 px chevrons between them, 6 px apart.
        let crumb = |icon: Option<Icon>, text, color| {
            div()
                .h_flex()
                .min_w_0()
                .gap_2()
                .text_color(color)
                .children(icon.map(|icon| icon.size_4().flex_shrink_0()))
                .child(div().truncate().child(text))
                .into_any_element()
        };
        // The account menu at the right end.
        let account = self.account_menu(window, cx);
        let page = Self::page_label(self.page);
        let crumbs: Vec<AnyElement> = match self.page.feature() {
            Some(feature) => vec![
                crumb(Some(feature_icon(feature)), feature_label(feature), muted),
                Icon::new(IconName::ChevronRight)
                    .size_3()
                    .flex_shrink_0()
                    .text_color(muted)
                    .into_any_element(),
                crumb(None, page, current),
            ],
            None => vec![crumb(Some(page_icon(self.page)), page, current)],
        };
        div()
            .h_flex()
            .flex_none()
            .h_16()
            .px_6()
            .gap_4()
            .child(toggle)
            .child(
                div()
                    .h_flex()
                    .min_w_0()
                    .gap_1p5()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .children(crumbs),
            )
            .child(div().flex_1())
            .children(account)
            .into_any_element()
    }
}
