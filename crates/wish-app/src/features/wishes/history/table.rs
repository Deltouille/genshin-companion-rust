//! The wish table: one row per wish, filtered by rarity, sorted by a column
//! (newest first by default), a page at a time. Which rows, in which order,
//! and each cell's text are `model.rs`'s; this draws them in HeroGPUI's
//! `Table`, HeroUI's secondary table: the columns' names on a grey band with a
//! short rule between two, the rows under it with hairlines, only the rows on
//! screen built.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Background, Context, FontWeight, Hsla, ImageSource, IntoElement,
    ParentElement as _, Pixels, SharedString, Styled as _, Window, div, img, linear_color_stop,
    linear_gradient, prelude::FluentBuilder as _, px,
};
use herogpui::theme::ActiveTheme as _;
use herogpui::{SortDescriptor, SortDirection, Table, TableColumn, TableRow, TableVariant};
use wish_core::data::GameData;
use wish_core::engine::{Analysis, Pull, RateUpOutcome};
use wish_core::model::{Pool, Rarity, Source, Wish};
use wish_ui::StyledExt as _;
use wish_ui::{Pager, Segmented, format, theme};

use super::model::{self, Col, Order, PAGE_SIZES, Paging};
use crate::app::images::Images;

/// The rows the wish table shows of one pool.
pub struct PullTable {
    analysis: Option<Arc<Analysis>>,
    pool: Option<Pool>,
    /// Per banner index of the pool: "Raiden Shogun · 4.3".
    banner_labels: Rc<Vec<String>>,
    /// Per pull: its number on its banner, from 1 (paimon.moe's "#Roll").
    rolls: Rc<Vec<Option<u32>>>,
    filter: [bool; 3],
    /// The column the rows are sorted by, if not the default (newest first).
    sort: Option<(Col, Order)>,
    /// Indices into the pool's pulls after filtering and sorting.
    rows: Vec<usize>,
    /// The page shown and how many rows a page holds.
    paging: Paging,
    cols: Vec<Col>,
    images: Arc<Images>,
    /// Bumped whenever the rows on the page change, so the table builds them
    /// again (it keeps the rows it built for the same identity).
    generation: u64,
}

/// A row's height in rem: room for the item's tile and some air around it.
const ROW_REMS: f32 = 4.0;
/// The header row's height in rem: HeroUI's 36 px.
const HEADER_REMS: f32 = 2.25;
/// The side of an item's tile in rem, big enough to tell the items apart.
const TILE_REMS: f32 = 3.0;
/// A cell's room on each side, as HeroUI's (`px-4`): the table's own padding
/// is taken off so a row's tint reaches its cells' edges.
const CELL_PADDING: f32 = 16.;

impl PullTable {
    pub(super) fn new() -> Self {
        Self {
            analysis: None,
            pool: None,
            banner_labels: Rc::default(),
            rolls: Rc::default(),
            filter: [true, true, true],
            sort: None,
            rows: Vec::new(),
            paging: Paging::first(),
            cols: Vec::new(),
            images: Arc::new(Images::default()),
            generation: 0,
        }
    }

    /// A column's width in rem: the item and the banner take what the others
    /// leave, from these widths up. They add up to 60.25 rem, so the table
    /// fits a 1280 px window beside the sidebar.
    fn base_rems(&self, col: Col) -> f32 {
        match col {
            Col::Item => 14.25,
            Col::Kind => 9.5,
            Col::Pity => 4.0,
            Col::RateUp => 8.0,
            // Without a rate-up column (Standard), the banner takes its room.
            Col::Banner if !self.cols.contains(&Col::RateUp) => 17.5,
            Col::Banner => 9.5,
            // Five digits: an account past ten thousand wishes in one pool.
            Col::Roll => 4.5,
            Col::Time => 10.5,
        }
    }

    /// Shows `pool`. Keeps the sort, filter and page size; the page goes
    /// back to the first when the pool changes, and stays in range otherwise.
    pub(super) fn set_pool(
        &mut self,
        analysis: Arc<Analysis>,
        pool: Pool,
        data: &GameData,
        images: Arc<Images>,
        filter: [bool; 3],
    ) {
        if self.pool != Some(pool) {
            self.paging.page = 0;
            self.sort = None;
        }
        self.images = images;
        self.banner_labels = Rc::new(model::banner_labels(data, pool));
        self.rolls = Rc::new(
            analysis
                .pool(pool)
                .map(|pool| pool.banner_rolls())
                .unwrap_or_default(),
        );
        self.cols = Col::of(pool);
        self.analysis = Some(analysis);
        self.pool = Some(pool);
        self.filter = filter;
        self.arrange();
    }

    pub(super) fn set_filter(&mut self, filter: [bool; 3]) {
        self.filter = filter;
        self.paging.page = 0;
        self.arrange();
    }

    /// Sorts the rows as the header asked, back on the first page.
    pub(super) fn sort_by(&mut self, descriptor: &SortDescriptor) {
        let Some(col) = self
            .cols
            .iter()
            .copied()
            .find(|col| col.name() == descriptor.column.as_ref())
        else {
            return;
        };
        let order = match descriptor.direction {
            SortDirection::Ascending => Order::Ascending,
            SortDirection::Descending => Order::Descending,
        };
        self.sort = Some((col, order));
        self.paging.page = 0;
        self.arrange();
    }

    /// Filters and sorts the rows, and keeps the page in range.
    fn arrange(&mut self) {
        self.rows = model::arrange(self.pulls(), &self.rolls, self.filter, self.sort);
        self.paging = self.paging.at(self.paging.page, self.rows.len());
        self.generation += 1;
    }

    /// How many pages the rows fill (at least one, so an empty table has a page).
    pub(super) fn pages(&self) -> usize {
        self.paging.pages(self.rows.len())
    }

    pub(super) fn paging(&self) -> Paging {
        self.paging
    }

    /// All the rows that pass the filter, on every page.
    pub(super) fn row_total(&self) -> usize {
        self.rows.len()
    }

    pub(super) fn set_page(&mut self, page: usize) {
        self.paging = self.paging.at(page, self.rows.len());
        self.generation += 1;
    }

    /// Changes the page size, keeping the first row shown on screen.
    pub(super) fn set_page_size(&mut self, page_size: usize) {
        self.paging = self.paging.resized(page_size);
        self.generation += 1;
    }

    /// The rows of the current page.
    fn visible(&self) -> &[usize] {
        &self.rows[self.paging.range(self.rows.len())]
    }

    fn pulls(&self) -> &[Pull] {
        let pool = self
            .pool
            .and_then(|pool| self.analysis.as_ref()?.pool(pool));
        pool.map_or(&[], |pool| pool.pulls.as_slice())
    }

    /// The wish entered by hand whose row has `key` (its id), if it is one.
    pub(super) fn manual_wish(&self, key: &str) -> Option<Wish> {
        self.pulls()
            .iter()
            .find(|pull| pull.wish.id.to_string() == key)
            .filter(|pull| pull.wish.source == Source::Manual)
            .map(|pull| pull.wish.clone())
    }

    /// The table, `selected` the key of the row selected, if any.
    pub(super) fn render(
        &self,
        label: SharedString,
        selected: Option<SharedString>,
        window: &mut Window,
        cx: &mut Context<super::HistoryView>,
    ) -> impl IntoElement {
        let rem = window.rem_size();
        let columns = self
            .cols
            .iter()
            .map(|col| {
                let column = TableColumn::new(col.name()).allows_sorting(true);
                let width = rem * self.base_rems(*col);
                // Every column has a floor, so the table never measures the
                // cells (on a virtual table, it would size the columns from the
                // rows on screen only).
                let column = column.min_width(width);
                match col {
                    Col::Item | Col::Banner => column,
                    Col::Pity | Col::Roll => column.width(width).align_header_end(true),
                    _ => column.width(width),
                }
            })
            .collect();
        let rows = Rc::new(Rows {
            selected: selected.clone(),
            analysis: self.analysis.clone(),
            pool: self.pool,
            page: self.visible().to_vec(),
            rolls: self.rolls.clone(),
            banner_labels: self.banner_labels.clone(),
            cols: self.cols.clone(),
            images: self.images.clone(),
            look: Look::new(rem, cx),
        });
        let count = rows.page.len();
        let identity = format!("{:?}-{}-{:?}", self.pool, self.generation, selected);
        let (keys, clicked) = (rows.clone(), rows.clone());
        let view = cx.entity().downgrade();
        let mut table = Table::new(Vec::new())
            .id("wish-table")
            .columns(columns)
            .variant(TableVariant::Secondary)
            .recipe(theme::FLUSH_TABLE)
            .row_height(rem * ROW_REMS)
            .heading_height(rem * HEADER_REMS)
            // The rows' viewport fills the card: HeroGPUI gives a virtual body a
            // fixed height (400 px unless told) that shrinks to a smaller box but
            // never grows into a taller one. The window is taller than any card.
            .max_h(window.viewport_size().height)
            .aria_label(label)
            .virtual_rows(
                count,
                identity,
                move |ix| keys.key(ix),
                move |ix| rows.row(ix),
            )
            // A click selects a row (a wish entered by hand can then be
            // deleted), drawn by the row itself: the table's own selection
            // adds a column of checkboxes.
            .on_row_click(move |ix, _, _, cx| {
                let key = clicked.key(*ix);
                view.update(cx, |view, cx| view.select_row(Some(key), cx))
                    .ok();
            })
            .on_sort_change(cx.listener(|view, descriptor: &SortDescriptor, _, cx| {
                view.table.sort_by(descriptor);
                view.select_row(None, cx);
            }))
            .empty_state(
                div()
                    .text_sm()
                    .text_color(cx.theme().colors.muted)
                    .child(t!("history-no-match")),
            );
        if let Some((col, order)) = self.sort {
            let direction = match order {
                Order::Ascending => SortDirection::Ascending,
                Order::Descending => SortDirection::Descending,
            };
            table = table.sort_descriptor(SortDescriptor::new(col.name(), direction));
        }
        // The band under the columns' names, round at the top only and flush
        // with the rows, as wide: the two make one shape whatever tints the
        // first row (HeroGPUI's own band, round at both ends, is left out by
        // the recipe).
        let band = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(rem * HEADER_REMS)
            .rounded_t(theme::radius(cx))
            .bg(theme::palette(cx).band);
        div()
            .relative()
            .size_full()
            .child(band)
            .child(table.size_full())
    }
}

/// The colours and sizes a row is drawn with, read from the theme once per
/// render: the rows are built later, without it.
struct Look {
    tile: Pixels,
    tile_radius: Pixels,
    tiles: [Background; 3],
    rarities: [Hsla; 3],
    muted: Hsla,
    /// How strongly a 4★ or 5★ row is tinted.
    tint: f32,
    /// The selected row's fill.
    selected: Hsla,
    /// A rate-up badge's text and fill: won, guaranteed, lost.
    outcomes: [(Hsla, Hsla); 3],
}

impl Look {
    fn new(rem: Pixels, cx: &App) -> Self {
        let palette = theme::palette(cx);
        let rarity = |r| theme::rarity(r, cx);
        Self {
            tile: rem * TILE_REMS,
            tile_radius: theme::radius(cx),
            tiles: [Rarity::Five, Rarity::Four, Rarity::Three].map(|r| theme::rarity_tile(r, cx)),
            rarities: [Rarity::Five, Rarity::Four, Rarity::Three].map(rarity),
            muted: cx.theme().colors.muted,
            tint: if cx.theme().is_dark() { 0.24 } else { 0.16 },
            selected: cx.theme().colors.default.color,
            outcomes: [
                theme::soft(palette.green),
                theme::soft(rarity(Rarity::Five)),
                theme::soft(palette.red),
            ],
        }
    }

    fn rarity(&self, rarity: Rarity) -> Hsla {
        self.rarities[model::rarity_ix(rarity)]
    }
}

/// The page's rows, kept for the table to build those on screen.
struct Rows {
    /// The key of the row selected.
    selected: Option<SharedString>,
    analysis: Option<Arc<Analysis>>,
    pool: Option<Pool>,
    /// Indices into the pool's pulls, in the order shown.
    page: Vec<usize>,
    rolls: Rc<Vec<Option<u32>>>,
    banner_labels: Rc<Vec<String>>,
    cols: Vec<Col>,
    images: Arc<Images>,
    look: Look,
}

impl Rows {
    fn pull(&self, ix: usize) -> Option<(&Pull, Option<u32>)> {
        let at = *self.page.get(ix)?;
        let pool = self.analysis.as_ref()?.pool(self.pool?)?;
        Some((pool.pulls.get(at)?, self.rolls.get(at).copied().flatten()))
    }

    /// A row's key: its wish's id, which stays when the filters change.
    fn key(&self, ix: usize) -> SharedString {
        self.pull(ix)
            .map(|(pull, _)| pull.wish.id.to_string().into())
            .unwrap_or_else(|| format!("row-{ix}").into())
    }

    fn row(&self, ix: usize) -> TableRow {
        let Some((pull, roll)) = self.pull(ix) else {
            return TableRow::new(Vec::new());
        };
        let look = &self.look;
        let rarity = pull.wish.rarity;
        let key = self.key(ix);
        let selected = self.selected.as_ref() == Some(&key);
        let cells = self.cols.iter().enumerate().map(|(position, col)| {
            let text = model::cell(pull, *col, &self.banner_labels, roll);
            let content = self.content(pull, *col, text.clone());
            // A 4★ or 5★ row is tinted with its rarity from the left, fading
            // out over its first two cells, as on paimon.moe, so they stand
            // out in a run of 3★.
            let tint = (rarity != Rarity::Three && position < 2).then(|| {
                let color = look.rarity(rarity);
                let (from, to) = if position == 0 {
                    (1., 0.45)
                } else {
                    (0.45, 0.)
                };
                linear_gradient(
                    90.,
                    linear_color_stop(color.opacity(look.tint * from), 0.),
                    linear_color_stop(color.opacity(look.tint * to), 1.),
                )
            });
            let cell = div()
                .size_full()
                .h_flex()
                .px(px(CELL_PADDING))
                .when(selected, |this| this.bg(look.selected))
                .when_some(tint.filter(|_| !selected), |this, tint| this.bg(tint))
                .when(matches!(col, Col::Pity | Col::Roll), |this| {
                    this.justify_end()
                })
                .child(content.min_w_0())
                .into_any_element();
            (SharedString::from(text), cell)
        });
        TableRow::from_labeled_cells(cells.collect::<Vec<_>>()).key(key)
    }

    fn content(&self, pull: &Pull, col: Col, text: String) -> gpui::Div {
        let look = &self.look;
        let rarity = pull.wish.rarity;
        match col {
            // The icon has its own slot so names stay aligned without one.
            Col::Item => div()
                .flex_1()
                .h_flex()
                .gap_3()
                .child(tile(look, rarity, self.images.item(&pull.wish)))
                .child(
                    div()
                        .truncate()
                        .when(rarity != Rarity::Three, |this| {
                            this.text_color(look.rarity(rarity))
                                .font_weight(FontWeight::SEMIBOLD)
                        })
                        .child(text),
                ),
            Col::Kind => div()
                .flex_1()
                .h_flex()
                .gap_1p5()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(look.rarity(rarity))
                        .child(format!("{}★", rarity.stars())),
                )
                .child(
                    div()
                        .truncate()
                        .text_color(look.muted)
                        .children(model::kind(pull.wish.item_type)),
                ),
            Col::RateUp => match pull.rate_up.map(|r| r.outcome()) {
                Some(outcome) => div().h_flex().child(outcome_badge(outcome, look)),
                None => div(),
            },
            Col::Banner | Col::Roll | Col::Time => div()
                .flex_1()
                .truncate()
                .text_color(look.muted)
                .when(col == Col::Roll, |this| this.text_right())
                .child(text),
            Col::Pity => div().child(text),
        }
    }
}

/// An item's icon on its rarity tile, or the bare tile while it has none.
fn tile(look: &Look, rarity: Rarity, icon: Option<ImageSource>) -> AnyElement {
    div()
        .size(look.tile)
        .flex_shrink_0()
        .rounded(look.tile_radius)
        .bg(look.tiles[model::rarity_ix(rarity)])
        .children(icon.map(|icon| img(icon).size_full()))
        .into_any_element()
}

/// A wish's 5★ or 4★ rate-up result as a soft badge: won green, guaranteed
/// gold, lost red (`wish_ui::outcome_badge`'s, drawn without the theme).
fn outcome_badge(outcome: RateUpOutcome, look: &Look) -> gpui::Div {
    let (text, fill) = match outcome {
        RateUpOutcome::Won => look.outcomes[0],
        RateUpOutcome::Guaranteed => look.outcomes[1],
        RateUpOutcome::Lost | RateUpOutcome::LostWhileGuaranteed => look.outcomes[2],
    };
    div()
        .px_2()
        .py_0p5()
        .rounded_full()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(text)
        .bg(fill)
        .child(format::outcome(outcome))
}

impl super::HistoryView {
    /// Shows page `page` (from 0) of the wish table.
    pub(super) fn set_page(&mut self, page: usize, cx: &mut Context<Self>) {
        self.selected = None;
        self.selected_manual = None;
        self.table.set_page(page);
        cx.notify();
    }

    pub(super) fn set_page_size(&mut self, page_size: usize, cx: &mut Context<Self>) {
        self.selected = None;
        self.selected_manual = None;
        self.table.set_page_size(page_size);
        cx.notify();
    }

    /// Selects the row with `key` (its wish's id), or none.
    pub(super) fn select_row(&mut self, key: Option<SharedString>, cx: &mut Context<Self>) {
        self.selected_manual = key.as_deref().and_then(|key| self.table.manual_wish(key));
        self.selected = key;
        cx.notify();
    }

    /// Under the table: the page size, which rows are shown, and the pages.
    pub(super) fn render_pager(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let table = &self.table;
        let (paging, pages, total) = (table.paging(), table.pages(), table.row_total());
        let (page, size) = (paging.page, paging.size);
        let shown = paging.shown(total);
        let sizes = PAGE_SIZES
            .iter()
            .fold(Segmented::new("page-size"), |sizes, n| {
                sizes.option(n.to_string())
            })
            .selected(PAGE_SIZES.iter().position(|n| *n == size).unwrap_or(0))
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                if let Some(size) = PAGE_SIZES.get(*ix) {
                    this.set_page_size(*size, cx);
                }
            }));
        div()
            .h_flex()
            .items_center()
            .gap_4()
            .px_4()
            .py_3()
            .border_t_1()
            .border_color(theme.colors.border)
            .text_sm()
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap_3()
                    .text_color(theme.colors.muted)
                    .child(t!("history-rows-per-page"))
                    .child(sizes),
            )
            .child(div().flex_1().text_color(theme.colors.muted).child(shown))
            // One page needs no navigation.
            .when(pages > 1, |this| {
                this.child(
                    Pager::new("history-pages")
                        .page(page + 1)
                        .pages(pages)
                        .on_change(cx.listener(|this, page: &usize, _, cx| {
                            this.set_page(page.saturating_sub(1), cx)
                        })),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_columns_fit_beside_the_sidebar() {
        let mut table = PullTable::new();
        table.cols = Col::of(Pool::CharacterEvent);
        let total: f32 = table.cols.iter().map(|col| table.base_rems(*col)).sum();
        assert!((total - 60.25).abs() < 1e-3, "{total}");
    }
}
