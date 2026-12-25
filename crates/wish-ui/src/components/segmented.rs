//! A segmented control: a few views or values, one always on.

use std::rc::Rc;

use gpui_kit::base::{Selectable as _, StyledExt as _};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, Size};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::controls::{ButtonExt as _, button};

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A choice between a few views or values, one always on: an outlined strip
/// split in segments, 32 px high, the current option filled with the primary
/// colour (the accent).
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct Segmented {
    id: ElementId,
    options: Vec<SharedString>,
    selected: usize,
    on_select: Option<SelectHandler>,
}

impl Segmented {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            selected: 0,
            on_select: None,
        }
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(label.into());
        self
    }

    /// The index of the current option.
    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    /// Called with the index of the option clicked, unless it is already the
    /// current one.
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Segmented {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // HeroUI's tabs: a grey pill track, the current segment a white pill
        // edged as a card, the others in the muted text colour. The kit
        // replays the caller's style over its selected state, which also
        // drops the hover layer there.
        let (track, text, muted) = (
            theme.tab_bar_segmented,
            theme.tab_active_foreground,
            theme.tab_foreground,
        );
        let fill = theme.tab_active;
        let mut children: Vec<AnyElement> = Vec::new();
        for (ix, label) in self.options.into_iter().enumerate() {
            let current = ix == self.selected;
            let on_select = self.on_select.clone();
            let segment = button(ix)
                .quiet(cx)
                .with_size(Size::Medium)
                .h_full()
                .font_weight(FontWeight::MEDIUM)
                .label(label)
                .rounded_full()
                .map(|this| {
                    if current {
                        this.selected(true)
                            .bg(fill)
                            .text_color(text)
                            .shadow(crate::theme::surface_shadow(cx))
                            .cursor_default()
                    } else {
                        this.text_color(muted)
                    }
                })
                .when_some(on_select.filter(|_| !current), |this, on_select| {
                    this.on_click(move |_, window, cx| on_select(&ix, window, cx))
                });
            children.push(segment.into_any_element());
        }
        div()
            .id(self.id)
            .h_flex()
            .flex_shrink_0()
            .h_8()
            .p(px(3.))
            .rounded_full()
            .bg(track)
            .children(children)
    }
}
