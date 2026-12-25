//! One sidebar entry, at the proportions of HeroUI Pro's sidebar.

use gpui_kit::base::StyledExt as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Icon;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, div, px,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A sidebar destination, as HeroUI Pro's sidebar draws its menu items: a
/// 36 px row with [`crate::theme::inner_radius`] and 8 px of padding, a 16 px
/// icon in the muted text colour in a 20 px box, 12 px apart from a 14 px
/// label. The current one is on the grey fill (`sidebar.primary`), its icon
/// in the text colour and its label medium; a hovered one takes the same
/// fill (`sidebar.accent`).
///
/// A page inside a [`super::NavGroup`] is [`NavItem::nested`]: no icon, nor
/// any ornament (the user's choice on 2026-11-17), 16 px in from its group,
/// a hairline guide down the middle of the indent. In the sidebar folded to
/// a rail ([`NavItem::rail`]) it is its icon alone, in a 36 px square, its
/// label in a tooltip.
///
/// GPUI Kit's `SidebarMenuItem` is a fixed 28 px rectangle, so this builds on
/// its `Button` instead, which keeps keyboard focus, activation and the
/// hover and pressed states.
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct NavItem {
    id: ElementId,
    label: SharedString,
    icon: Option<Icon>,
    active: bool,
    rail: bool,
    indent: bool,
    on_click: Option<ClickHandler>,
}

impl NavItem {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl Into<Icon>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: Some(icon.into()),
            active: false,
            rail: false,
            indent: true,
            on_click: None,
        }
    }

    /// A page of a feature group, listed under the group's header.
    pub fn nested(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            active: false,
            rail: false,
            indent: true,
            on_click: None,
        }
    }

    /// Marks the page shown.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Draws the entry as the sidebar's rail does: its icon alone, centred in
    /// a 36 px square, its label in a tooltip. An entry without icon (a
    /// group's page) is never in the rail.
    pub fn rail(mut self, rail: bool) -> Self {
        self.rail = rail;
        self
    }

    /// A group's page listed on its own (in the rail's menu of a group): not
    /// indented under a header, no guide.
    pub fn unindented(mut self) -> Self {
        self.indent = false;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// The button under a sidebar entry or a group's header: no fill of its
/// own, the grey fill (`sidebar.accent`) when hovered or pressed, `text` for
/// its text and icons.
pub fn nav_button(id: impl Into<ElementId>, text: Hsla, cx: &App) -> Button {
    let theme = cx.theme();
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(theme.transparent)
                .foreground(text)
                .hover(theme.sidebar_accent)
                .active(theme.sidebar_accent),
        )
        .cursor_pointer()
}

/// A sidebar icon: 16 px in a 20 px box, as HeroUI's menu icons.
pub fn nav_icon(icon: Icon, color: Hsla) -> impl IntoElement {
    div()
        .size_5()
        .flex_shrink_0()
        .h_flex()
        .justify_center()
        .child(icon.size_4().text_color(color))
}

impl RenderOnce for NavItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let label = if self.active {
            t!("ui-current-page", label = self.label.as_ref())
        } else {
            self.label.to_string()
        };
        let nested = self.icon.is_none();
        let rail = self.rail && !nested;
        let round = crate::theme::inner_radius(cx);
        // The current page on the grey fill, drawn behind the button so
        // hovering it changes nothing.
        let (fill, text) = if self.active {
            (theme.sidebar_primary, theme.sidebar_primary_foreground)
        } else {
            (theme.transparent, theme.sidebar_foreground)
        };
        let icon_color = if self.active {
            text
        } else {
            theme.muted_foreground
        };
        let icon = self.icon.map(|icon| nav_icon(icon, icon_color));
        let button = nav_button(self.id, text, cx)
            .rounded(round)
            .accessibility_label(label);
        if rail {
            let tooltip = self.label.clone();
            let button = button
                .size_9()
                .tooltip(tooltip)
                .child(div().size_full().h_flex().justify_center().children(icon))
                .when_some(self.on_click, |this, on_click| {
                    this.on_click(move |event, window, cx| on_click(event, window, cx))
                });
            return div()
                .size_9()
                .flex_shrink_0()
                .rounded(round)
                .bg(fill)
                .child(button)
                .into_any_element();
        }
        let button = button
            .w_full()
            .h_9()
            .px_2()
            .child(
                div().w_full().h_flex().gap_3().children(icon).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .font_weight(if self.active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .truncate()
                        .child(self.label),
                ),
            )
            .when_some(self.on_click, |this, on_click| {
                this.on_click(move |event, window, cx| on_click(event, window, cx))
            });
        let entry = div().w_full().rounded(round).bg(fill).child(button);
        if !(nested && self.indent) {
            return entry.into_any_element();
        }
        // HeroUI's tree: the page 16 px in, a guide of the text colour at
        // 10% down the middle of the indent, joining the next row's across
        // the 2 px between them.
        let guide = theme.sidebar_foreground.opacity(0.1);
        div()
            .relative()
            .w_full()
            .pl_4()
            .child(
                div()
                    .absolute()
                    .left_2()
                    .top(px(-1.))
                    .bottom(px(-1.))
                    .w(px(1.))
                    .bg(guide),
            )
            .child(entry)
            .into_any_element()
    }
}
