//! History of one banner type: every wish newest first, or banner by banner.

mod banner_model;
mod banners;
mod charts;
mod manual_counting;
mod model;
mod stats;
mod summary;
mod table;

use std::sync::Arc;

use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _,
};
use wish_core::data::GameData;
use wish_core::engine::Analysis;
use wish_core::model::{Pool, Rarity, Server, Wish};
use wish_ui::StyledExt as _;
use wish_ui::{PickerEvent, PickerItem, PickerState};

use crate::app::images::Images;
use crate::app::{Library, Session};
use banner_model::{BannerSort, FiveFilter, FiveSort};
use herogpui::theme::ActiveTheme as _;
use model::rarity_ix;
use table::PullTable;
use wish_ui::{PageFrame, Segmented, card, filter_chip, format};

/// The height of the charts above the table, in rem.
const CHARTS_REMS: f32 = 12.0;
/// The window height, in rem, below which the charts give their room to the
/// table (which then keeps about seven rows at 800 px).
const CHARTS_MIN_WINDOW_REMS: f32 = 50.0;

/// The tabs of a banner type's history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryTab {
    /// Every wish, newest first.
    Wishes,
    /// The banner type in figures, and its 5★ history.
    Stats,
    /// One card per banner, with its art and numbers.
    Banners,
}

impl HistoryTab {
    const ALL: [HistoryTab; 3] = [Self::Wishes, Self::Stats, Self::Banners];

    fn label(self) -> String {
        match self {
            Self::Wishes => t!("history-mode-wishes"),
            Self::Stats => t!("history-mode-stats"),
            Self::Banners => t!("history-mode-banners"),
        }
    }
}

/// What the page shows, kept for the figures and banners tabs.
struct Shown {
    analysis: Arc<Analysis>,
    pool: Pool,
    data: Arc<GameData>,
    images: Arc<Images>,
    /// The account's server, whose clock says which banner is open.
    server: Option<Server>,
}

/// What the counting controls ask for, carried out in `manual_counting.rs`.
enum ManualAction {
    /// Add this many 3★ wishes without an item, made now.
    AddThreeStars(Pool, u32),
    /// Ask which 4★ or 5★ to add.
    AddItem(Pool),
    /// Delete a wish entered by hand.
    Delete(Wish),
}

/// The history page of one banner type: the wish table, its figures or its
/// banners, and the controls to count wishes by hand.
///
/// An entity: it keeps its own state (the table, the view and filters, the
/// selected row) between renders. It holds the library and the session and
/// observes both, so it reloads itself when the data or the selected account
/// changes. The shell only tells it which banner type to show
/// ([`HistoryView::set_pool`]), since routing is the shell's job.
pub struct HistoryView {
    library: Entity<Library>,
    session: Entity<Session>,
    /// The banner type to show, chosen by the shell.
    pool: Option<Pool>,
    table: PullTable,
    /// The key (wish id) of the row selected.
    selected: Option<SharedString>,
    shown: Option<Shown>,
    mode: HistoryTab,
    /// Which rarities are listed: 5★, 4★, 3★.
    rarities: [bool; 3],
    /// The figures tab's 5★ history: which outcomes it lists, in what order.
    five_filter: FiveFilter,
    five_sort: Entity<PickerState<FiveSort>>,
    /// The banners tab's cards: of which major version (all for `None`), in what
    /// order.
    banner_version: Entity<PickerState<Option<u32>>>,
    banner_sort: Entity<PickerState<BannerSort>>,
    /// Show the controls to count wishes by hand.
    manual_counting: bool,
    /// The selected row, when it is a wish entered by hand.
    selected_manual: Option<Wish>,
    _subscriptions: Vec<Subscription>,
}

impl HistoryView {
    pub fn new(session: Entity<Session>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let library = session.read(cx).library().clone();
        let five_sort = cx.new(|cx| PickerState::new(five_sorts(), Some(0), cx));
        let banner_version = cx.new(|cx| PickerState::new(versions(&[]), Some(0), cx));
        let banner_sort = cx.new(|cx| PickerState::new(banner_sorts(), Some(0), cx));
        let subscriptions = vec![
            cx.observe(&library, |this, _, cx| this.refresh(cx)),
            cx.observe(&session, |this, _, cx| this.refresh(cx)),
            // A new order or version: draw again with it.
            cx.subscribe(&five_sort, |_, _, _: &PickerEvent<FiveSort>, cx| {
                cx.notify()
            }),
            cx.subscribe(&banner_version, |_, _, _: &PickerEvent<Option<u32>>, cx| {
                cx.notify()
            }),
            cx.subscribe(&banner_sort, |_, _, _: &PickerEvent<BannerSort>, cx| {
                cx.notify()
            }),
        ];
        Self {
            library,
            session,
            pool: None,
            table: PullTable::new(),
            selected: None,
            shown: None,
            mode: HistoryTab::Wishes,
            rarities: [true, true, true],
            five_filter: FiveFilter::All,
            five_sort,
            banner_version,
            banner_sort,
            manual_counting: false,
            selected_manual: None,
            _subscriptions: subscriptions,
        }
    }

    /// Shows `pool`, the banner type the shell routed to.
    pub fn set_pool(&mut self, pool: Pool, cx: &mut Context<Self>) {
        self.pool = Some(pool);
        self.refresh(cx);
    }

    /// Reloads what the page shows from the library and the session, after
    /// either of them changed or the banner type did.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(pool) = self.pool else {
            return;
        };
        let library = self.library.read(cx);
        let Some(data) = library.data().cloned() else {
            return;
        };
        let manual_counting = library.settings(cx).manual_counting;
        let images = library.images(cx).clone();
        let summary = self.session.read(cx).summary(cx);
        let server = summary.and_then(|summary| summary.account.server);
        let analysis = match summary {
            Some(summary) => summary.analysis.clone(),
            // Counting by hand from scratch: an empty page with the controls.
            None if manual_counting => Arc::new(Analysis {
                pools: Vec::new(),
                monthly: Vec::new(),
            }),
            None => return,
        };
        self.set_manual_counting(manual_counting, cx);
        self.show(analysis, pool, data, images, server, cx);
    }

    /// Shows `pool` of `analysis`. Keeps the filter and view when only the
    /// data changed, resets them when the page now shows another pool.
    fn show(
        &mut self,
        analysis: Arc<Analysis>,
        pool: Pool,
        data: Arc<GameData>,
        images: Arc<Images>,
        server: Option<Server>,
        cx: &mut Context<Self>,
    ) {
        let other_pool = self.shown.as_ref().map(|s| s.pool) != Some(pool);
        if other_pool {
            self.rarities = [true, true, true];
            self.mode = HistoryTab::Wishes;
            self.five_filter = FiveFilter::All;
        }
        // The pickers' options, in the language now: the same choice kept,
        // the first on another banner type.
        let majors = analysis
            .pool(pool)
            .map(|shown| banner_model::majors(shown, data.banners.for_pool(pool)))
            .unwrap_or_default();
        keep_choice(&self.five_sort, five_sorts(), other_pool, cx);
        keep_choice(&self.banner_version, versions(&majors), other_pool, cx);
        keep_choice(&self.banner_sort, banner_sorts(), other_pool, cx);
        // The selected wish may be gone.
        self.selected = None;
        self.selected_manual = None;
        let rarities = self.rarities;
        let (table_analysis, table_data, table_images) =
            (analysis.clone(), data.clone(), images.clone());
        self.table
            .set_pool(table_analysis, pool, &table_data, table_images, rarities);
        self.shown = Some(Shown {
            analysis,
            pool,
            data,
            images,
            server,
        });
        cx.notify();
    }

    fn set_manual_counting(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.manual_counting != on {
            self.manual_counting = on;
            cx.notify();
        }
    }

    /// Shows tab `tab`: the wish list, the figures, the banners.
    pub fn show_tab(&mut self, tab: HistoryTab, cx: &mut Context<Self>) {
        self.mode = tab;
        cx.notify();
    }

    fn toggle(&mut self, rarity: Rarity, shown: bool, cx: &mut Context<Self>) {
        self.rarities[rarity_ix(rarity)] = shown;
        let filter = self.rarities;
        self.table.set_filter(filter);
        cx.notify();
    }
}

impl Render for HistoryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self
            .shown
            .as_ref()
            .map_or_else(|| t!("history-title"), |s| s.pool.display_name());
        let mode = self.mode;
        let switch = HistoryTab::ALL
            .iter()
            .fold(Segmented::new("history-mode"), |switch, tab| {
                switch.option(tab.label())
            })
            .selected(
                HistoryTab::ALL
                    .iter()
                    .position(|tab| *tab == mode)
                    .unwrap_or(0),
            )
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                if let Some(tab) = HistoryTab::ALL.get(*ix) {
                    this.mode = *tab;
                    cx.notify();
                }
            }));
        let filters =
            div()
                .h_flex()
                .gap_2()
                .children([Rarity::Five, Rarity::Four, Rarity::Three].map(|rarity| {
                    let on = self.rarities[rarity_ix(rarity)];
                    let color = match rarity {
                        Rarity::Three => wish_ui::theme::palette(cx).blue,
                        rarity => wish_ui::theme::rarity(rarity, cx),
                    };
                    filter_chip(
                        SharedString::from(format!("show-{}", rarity.stars())),
                        format!("{}★", rarity.stars()),
                        color,
                        on,
                        cx,
                    )
                    .tooltip(if on {
                        t!("history-hide-rarity", stars = rarity.stars())
                    } else {
                        t!("history-show-rarity", stars = rarity.stars())
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(rarity, !on, cx)))
                }));
        let manual = self
            .shown
            .as_ref()
            .filter(|_| self.manual_counting)
            .map(|shown| self.render_manual_controls(shown.pool, cx));
        let toolbar = div()
            .h_flex()
            .flex_wrap()
            .gap_4()
            .child(switch)
            .when(mode == HistoryTab::Wishes, |this| this.child(filters))
            .children(manual);

        let body = match mode {
            // The charts, then the table filling the rest of the page. The table
            // scrolls on its own, so the page does not: on a window too short to
            // leave the table room, the charts step aside.
            HistoryTab::Wishes => div()
                .size_full()
                .child(
                    div()
                        .v_flex()
                        .size_full()
                        .gap_4()
                        .px_6()
                        .pt_2()
                        .pb_6()
                        .when(
                            window.viewport_size().height
                                >= window.rem_size() * CHARTS_MIN_WINDOW_REMS,
                            |this| this.children(self.render_charts(cx)),
                        )
                        .child(
                            card(cx)
                                .flex_1()
                                .min_h_0()
                                .overflow_hidden()
                                .child(
                                    // HeroUI's secondary table in the card:
                                    // the header's band set in from its
                                    // edges, 14 px text, rows tall enough
                                    // for icons big enough to tell apart.
                                    div().flex_1().min_h_0().px_2().pt_2().text_sm().child(
                                        self.table.render(
                                            t!("history-table-label", title = title.as_str())
                                                .into(),
                                            self.selected.clone(),
                                            window,
                                            cx,
                                        ),
                                    ),
                                )
                                .child(self.render_pager(cx)),
                        ),
                )
                .into_any_element(),
            HistoryTab::Stats => self.render_stats(window, cx),
            HistoryTab::Banners => self.render_banners(window, cx),
        };

        PageFrame::new(title, body)
            .when_some(self.render_figures(cx), |frame, figures| {
                frame.summary(figures)
            })
            .toolbar(toolbar)
            .body_scrolls()
    }
}

impl HistoryView {
    /// Under the title, the banner type at a glance: its wishes and what they
    /// cost, 5★ and 4★ pity out of the hard pity, and the odds of the next
    /// 5★ where the banner has a 50/50.
    fn render_figures(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let shown = self.shown.as_ref()?;
        let pool = shown.analysis.pool(shown.pool)?;
        let colors = &cx.theme().colors;
        let counters = pool.counters;
        let figure = |label: String, value: gpui::AnyElement| {
            div()
                .v_flex()
                .gap_0p5()
                .child(wish_ui::stat_label(label, cx))
                .child(value)
        };
        let number = |text: String, color: gpui::Hsla| {
            div()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(color)
                .child(text)
        };
        let wishes = div()
            .h_flex()
            .gap_2()
            .child(number(format::count(counters.total), colors.foreground))
            .child(div().text_sm().text_color(colors.muted).child(t!(
                "history-primogem-count",
                count = format::primogems(counters.total)
            )));
        let pity = |pity: u32, hard: u32, rarity: Rarity| {
            number(
                t!("history-pity-of", pity = pity, hard = hard),
                wish_ui::theme::rarity(rarity, cx),
            )
        };
        let next = pool.guarantee.map(|guarantee| {
            let gold = wish_ui::theme::rarity(Rarity::Five, cx);
            if guarantee.five {
                wish_ui::badge(t!("history-guaranteed"), wish_ui::theme::soft(gold), cx)
            } else {
                wish_ui::badge(
                    format::next_rate_up(pool.pool, false),
                    (colors.muted, colors.default.color),
                    cx,
                )
            }
        });
        Some(
            div()
                .h_flex()
                .flex_wrap()
                .gap_x_8()
                .gap_y_2()
                .child(figure(t!("history-wishes"), wishes.into_any_element()))
                .child(figure(
                    t!("history-five-pity-label"),
                    pity(counters.pity5, pool.pool.hard_pity_five(), Rarity::Five)
                        .into_any_element(),
                ))
                .child(figure(
                    t!("history-four-pity-label"),
                    pity(counters.pity4, pool.pool.hard_pity_four(), Rarity::Four)
                        .into_any_element(),
                ))
                .children(next.map(|next| {
                    figure(
                        t!("history-next-five-label"),
                        div().h_flex().child(next).into_any_element(),
                    )
                })),
        )
    }
}

/// The orders of the 5★ history, in the current language.
fn five_sorts() -> Vec<PickerItem<FiveSort>> {
    FiveSort::ALL
        .iter()
        .map(|sort| PickerItem::new(sort.label(), *sort))
        .collect()
}

/// The orders of the banner cards.
fn banner_sorts() -> Vec<PickerItem<BannerSort>> {
    BannerSort::ALL
        .iter()
        .map(|sort| PickerItem::new(sort.label(), *sort))
        .collect()
}

/// Every version, then each major version wished on, newest first.
fn versions(majors: &[u32]) -> Vec<PickerItem<Option<u32>>> {
    std::iter::once(PickerItem::new(t!("history-all-versions"), None))
        .chain(
            majors
                .iter()
                .map(|major| PickerItem::new(t!("history-version", major = *major), Some(*major))),
        )
        .collect()
}

/// Gives a picker its options anew, keeping its choice, or going back to the
/// first when `reset` (another banner type) or when the choice is gone.
fn keep_choice<V: Clone + PartialEq + 'static>(
    state: &Entity<PickerState<V>>,
    items: Vec<PickerItem<V>>,
    reset: bool,
    cx: &mut Context<HistoryView>,
) {
    state.update(cx, |state, cx| {
        state.set_items(items, cx);
        if reset || state.selected_value().is_none() {
            state.set_selected_index(Some(0), cx);
        }
    });
}
