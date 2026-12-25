//! A feature's group in the sidebar: its header, folding, and its pages.

use gpui_kit::assets::IconName;
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window, div,
};

use super::NavItem;
use super::nav_item::{nav_button, nav_icon};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A feature in the sidebar (the wish counter, a planner…): a header drawn as
/// a [`NavItem`] (HeroUI's parent item), its 14 px chevron last, and when
/// unfolded the feature's pages ([`NavItem::nested`]) right under it, 2 px
/// apart, each indented with its guide.
///
/// The header is not filled when one of its pages is shown (the page is);
/// its icon turns from the muted text colour to the text colour.
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct NavGroup {
    id: ElementId,
    label: SharedString,
    icon: Icon,
    current: bool,
    expanded: bool,
    items: Vec<NavItem>,
    on_click: Option<ClickHandler>,
}

impl NavGroup {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl Into<Icon>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into(),
            current: false,
            expanded: true,
            items: Vec::new(),
            on_click: None,
        }
    }

    /// One of the group's pages is shown.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// Whether the pages are listed under the header.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = NavItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Called when the header is clicked (fold or unfold the group).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for NavGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (current, expanded) = (self.current, self.expanded);
        let read_aloud = if expanded {
            t!("ui-expanded", label = self.label.as_ref())
        } else {
            t!("ui-collapsed", label = self.label.as_ref())
        };
        // As an entry (HeroUI's parent item): the icon muted, or in the text
        // colour while one of its pages is shown; the chevron last, 14 px.
        let icon_color = if current {
            theme.sidebar_primary_foreground
        } else {
            theme.muted_foreground
        };
        let header = nav_button(self.id, theme.sidebar_foreground, cx)
            .w_full()
            .h_9()
            .px_2()
            .rounded(crate::theme::inner_radius(cx))
            .accessibility_label(read_aloud)
            .child(
                div()
                    .w_full()
                    .h_flex()
                    .gap_3()
                    .child(nav_icon(self.icon, icon_color))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .truncate()
                            .child(self.label),
                    )
                    .child(
                        Icon::new(if expanded {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .size_3p5()
                        .text_color(theme.muted_foreground),
                    ),
            )
            .when_some(self.on_click, |this, on_click| {
                this.on_click(move |event, window, cx| on_click(event, window, cx))
            });

        // Its pages right under it, 2 px apart as every row; each indents
        // itself (`NavItem::nested`).
        div()
            .v_flex()
            .gap_0p5()
            .child(header)
            .when(expanded && !self.items.is_empty(), |this| {
                this.children(self.items)
            })
    }
}
