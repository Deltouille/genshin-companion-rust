//! The app's buttons and chips: HeroGPUI's `Button` (HeroUI's pill, its
//! keyboard, focus ring and accessibility), at 32 px with 14 px medium text.
//!
//! [`Button`] keeps the builders the pages use (`label`, `icon`, `on_click`,
//! `primary`, `tooltip`…) and turns them into HeroGPUI's at render, so the
//! pages don't follow HeroGPUI's renames. For a choice in a list, use
//! [`super::picker`]; for a text field, [`super::input`].
//!
//! Everything clickable shows the pointing hand (HeroGPUI's
//! `cursor_interactive`), and an unavailable button the arrow.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Hsla, IntoElement, ParentElement,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, px,
};
use herogpui::core::element_id;
use herogpui::theme::ActiveTheme as _;
use herogpui::{Size, Tooltip, Variant};

use crate::{Icon, IconName};

/// A button: a 32 px pill with medium 14 px text, on the grey `default`
/// fill. `.primary()` puts it on the accent, `.danger()` on red, [`Button::quiet`]
/// takes the fill away. Give it a label: an icon-only button is an
/// [`icon_button`].
///
/// A button taller than the control (a card) takes its height (`.h(…)`), not
/// its content's: while a press plays, HeroGPUI lays one sized by its content
/// out at 32 px, and a press off the middle of it is lost.
pub fn button(id: impl Into<ElementId>) -> Button {
    Button::new(id)
}

/// See [`button`].
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct Button {
    id: ElementId,
    inner: herogpui::Button,
    icon: Option<Icon>,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    tooltip: Option<SharedString>,
    children: Vec<AnyElement>,
    /// A text colour of its own (a quiet button's, a chip's).
    text: Option<Hsla>,
}

impl Button {
    fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            inner: herogpui::Button::new(id.clone())
                .size(Size::Sm)
                .variant(Variant::Tertiary)
                // A little more room than HeroUI's small button for the labels.
                .padding_x(px(16.))
                .font_weight(FontWeight::MEDIUM),
            id,
            icon: None,
            label: None,
            accessibility_label: None,
            tooltip: None,
            children: Vec::new(),
            text: None,
        }
    }

    /// The text on it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// What a press (or Enter and Space with the focus on it) does.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.inner = self.inner.on_press(handler);
        self
    }

    /// On the accent: the page's main action.
    pub fn primary(mut self) -> Self {
        self.inner = self.inner.variant(Variant::Primary);
        self
    }

    /// On red: an action that removes something.
    pub fn danger(mut self) -> Self {
        self.inner = self.inner.variant(Variant::Danger);
        self
    }

    /// Edged instead of filled.
    pub fn outline(mut self) -> Self {
        self.inner = self.inner.variant(Variant::Outline);
        self
    }

    /// 28 px, with 12 px text, in a dense row.
    pub fn small(mut self) -> Self {
        self.inner = self
            .inner
            .height(px(28.))
            .padding_x(px(12.))
            .text_size(px(12.));
        self
    }

    /// Shows a spinner and takes no press while `loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.inner = self.inner.is_pending(loading);
        self
    }

    /// What it does, for assistive technology (its label by default).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// A tooltip with `text` on hover and focus.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Disables the button when `disabled`: dimmed, no press, the arrow
    /// cursor.
    pub fn unavailable(mut self, disabled: bool) -> Self {
        self.inner = self.inner.is_disabled(disabled);
        self
    }

    /// A button without fill: a layer of its text colour when hovered.
    pub fn quiet(self, cx: &App) -> Self {
        let text = cx.theme().colors.foreground;
        self.quiet_in(text, cx)
    }

    /// [`Button::quiet`] on a surface of its own, with text and hover layers
    /// of `text`: the sidebar.
    pub fn quiet_in(mut self, text: Hsla, cx: &App) -> Self {
        let hover = text.opacity(if cx.theme().is_dark() { 0.06 } else { 0.08 });
        self.inner = self.inner.variant(Variant::Ghost).hover_bg(hover);
        self.text = Some(text);
        self
    }

    /// Its own fill, text and hover colours (a chip, a sidebar entry).
    pub fn colors(mut self, fill: Hsla, text: Hsla, hover: Hsla) -> Self {
        self.inner = self.inner.variant(Variant::Ghost).bg(fill).hover_bg(hover);
        self.text = Some(text);
        self
    }

    /// As wide as the row gives it.
    pub fn full_width(mut self) -> Self {
        self.inner = self.inner.full_width(true);
        self
    }

    /// A square holding only its icon.
    fn icon_only(mut self) -> Self {
        self.inner = self.inner.is_icon_only(true).padding_x(px(0.));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            mut inner,
            icon,
            label,
            accessibility_label,
            tooltip,
            children,
            text,
        } = self;
        if let Some(name) = accessibility_label.or_else(|| label.clone()) {
            inner = inner.aria_label(name);
        }
        // Its own text colour (a quiet button's) unless the caller gave one.
        if let Some(text) = text
            && inner.style().text.color.is_none()
        {
            inner = inner.text_color(text);
        }
        // HeroGPUI puts a `label` before the children: the icon goes first.
        let inner = inner.children(icon).children(label).children(children);
        match tooltip {
            Some(text) => Tooltip::new(text)
                .id(element_id::scoped(&id, "tooltip"))
                .child(inner)
                .into_any_element(),
            None => inner.into_any_element(),
        }
    }
}

/// A round button holding only an icon, as high as [`button`]. It has no
/// visible text, so it takes an accessibility label, which its tooltip shows
/// too.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: impl Into<Icon>,
    label: impl Into<SharedString>,
) -> Button {
    let label = label.into();
    Button::new(id)
        .icon(icon)
        .icon_only()
        .accessibility_label(label.clone())
        .tooltip(label)
}

/// A filter that is on or off, as a chip: on, it is tinted with `color` and
/// ticked; off, only outlined. The tick says the state as well as the colour
/// does.
pub fn filter_chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    color: Hsla,
    on: bool,
    cx: &App,
) -> Button {
    let colors = &cx.theme().colors;
    let chip = Button::new(id).padding(px(12.)).label(label);
    if on {
        chip.colors(color.opacity(0.16), color, color.opacity(0.3))
            .icon(IconName::Check)
    } else {
        let (border, muted) = (colors.border, colors.muted);
        chip.outline().border_color(border).text_color(muted)
    }
}

impl Button {
    /// The room on each side of the label.
    fn padding(mut self, x: gpui::Pixels) -> Self {
        self.inner = self.inner.padding_x(x);
        self
    }
}
