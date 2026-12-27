//! A segmented control: a few views or values, one always on.

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};
use herogpui::{TabItem, Tabs, TabsSize};

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A choice between a few views or values, one always on: HeroGPUI's tabs
/// (HeroUI's: a grey pill track, the current segment a white pill edged as a
/// card, the others in the muted text colour), 32 px high. The arrow keys move
/// between the segments.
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

    /// Called with the index of the option chosen, unless it is already the
    /// current one.
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Segmented {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = self
            .options
            .into_iter()
            .enumerate()
            .map(|(ix, label)| TabItem::new(ix.to_string(), label))
            .collect();
        let current = self.selected;
        let mut tabs = Tabs::new(self.id, items, current.to_string())
            .selected_key(current.to_string())
            .size(TabsSize::Md);
        if let Some(on_select) = self.on_select {
            tabs = tabs.on_selection_change(move |key, window, cx| {
                if let Ok(ix) = key.parse::<usize>()
                    && ix != current
                {
                    on_select(&ix, window, cx);
                }
            });
        }
        tabs
    }
}
