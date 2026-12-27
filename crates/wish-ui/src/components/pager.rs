//! Page navigation for long tables (the wish history).

use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, Window};
use herogpui::{Pagination, Size};

type PageHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Page navigation, as HeroUI's pagination: Previous, the page numbers around
/// the current one with the first and last (an ellipsis for the others), and
/// Next; the current page is filled. 32 px high.
///
/// Pages count from 1.
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct Pager {
    id: ElementId,
    page: usize,
    pages: usize,
    on_change: Option<PageHandler>,
}

impl Pager {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            page: 1,
            pages: 1,
            on_change: None,
        }
    }

    /// The page shown, from 1.
    pub fn page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }

    pub fn pages(mut self, pages: usize) -> Self {
        self.pages = pages;
        self
    }

    /// Called with the page asked for, from 1.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Pager {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut pager = Pagination::new(self.id, self.page, self.pages)
            .size(Size::Sm)
            .navigation_labels(t!("ui-previous"), t!("ui-next"));
        if let Some(on_change) = self.on_change {
            pager = pager.on_change(move |page, window, cx| on_change(page, window, cx));
        }
        pager
    }
}
