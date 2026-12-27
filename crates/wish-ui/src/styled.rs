//! The layout shorthands every view uses.

use gpui::Styled;

/// Rows and columns in one call.
pub trait StyledExt: Styled + Sized {
    /// Lays children out in a row, centred on the cross axis.
    fn h_flex(self) -> Self {
        self.flex().flex_row().items_center()
    }

    /// Lays children out in a column, stretching them across the cross axis
    /// (no cross-axis alignment: a child keeps the width it is given).
    fn v_flex(self) -> Self {
        self.flex().flex_col()
    }
}

impl<T: Styled> StyledExt for T {}

/// A scrolling column, as the pages and panels scroll.
pub trait ScrollExt {
    /// Scrolls the content up and down when it is taller than the element.
    fn overflow_y_scrollbar(self) -> Self;
}

impl ScrollExt for gpui::Stateful<gpui::Div> {
    fn overflow_y_scrollbar(self) -> Self {
        use gpui::StatefulInteractiveElement as _;
        self.overflow_y_scroll()
    }
}
