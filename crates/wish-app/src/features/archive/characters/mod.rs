//! The character archive's entity: the filters, the open character and its
//! level sliders, kept while the user goes elsewhere (this file); `list.rs`
//! and `page.rs` draw the list and a character's page, `collection.rs` what
//! the account owns of it. What they show is `model.rs` (pure, tested alone).

mod collection;
mod list;
mod model;
mod page;

use std::collections::BTreeSet;

use gpui::{
    AppContext as _, Context, Entity, FocusHandle, IntoElement, Render, Subscription, Window,
};
use wish_core::planner::Level;
use wish_ui::{InputEvent, InputState};
use wish_ui::{SliderEvent, SliderState};

use super::card_rows::CardRows;
use super::shared::HeroHeight;
use super::{Sort, filters, level_options};
use crate::app::{Library, Session};
use wish_ui::{PickerEvent, PickerState};

/// Opens the ascension planner (the shell's way to it: pages don't know each
/// other).
pub type OpenPlanner = std::rc::Rc<dyn Fn(&mut Window, &mut gpui::App)>;

/// Archive → Characters: the list with its filters and sort, and one
/// character's page when one is open, with its level sliders.
pub struct CharactersView {
    session: Entity<Session>,
    library: Entity<Library>,
    /// The way to the planner, from a character's page.
    open_planner: OpenPlanner,
    search: Entity<InputState>,
    /// The elements, weapon types and rarities shown; none means all.
    elements: BTreeSet<&'static str>,
    weapons: BTreeSet<&'static str>,
    stars: BTreeSet<u8>,
    /// Only the characters marked as favourites.
    favourites: bool,
    /// Both parts of the list, or only what the account owns, or not.
    status: model::Status,
    /// The cards at the compact density's size.
    compact: bool,
    sort: Sort,
    /// The sort picker.
    sort_select: Entity<PickerState<Sort>>,
    /// The order turned round.
    reversed: bool,
    /// The filter drawer, and what has the keyboard while it is open.
    drawer: wish_ui::DrawerState,
    drawer_focus: FocusHandle,
    /// The list's cards, only the rows near the window built.
    cards: CardRows,
    /// How tall a page's banner was drawn last.
    hero: HeroHeight,
    /// The character whose page is open (a genshin-db key).
    open: Option<String>,
    /// The row of the ascension table picked: the level whose cost shows (an
    /// index into [`model::ascension_bounds`]).
    level_row: usize,
    /// The tab of a character's page shown.
    tab: CharacterTab,
    /// The talent level the values are shown at, 1 to 15.
    talent_level: Entity<SliderState>,
    /// The owned character's level, on its page.
    owned_level: Entity<PickerState<usize>>,
    /// The weapon it holds, among the account's copies of its type (a copy's
    /// id; none for no weapon).
    held_weapon: Entity<PickerState<Option<i64>>>,
    /// What the page's controls were last set from: the character and its
    /// owned level. The sliders open at the level the player has.
    synced: Option<(String, Option<Level>)>,
    _subscriptions: Vec<Subscription>,
}

/// The talent level the values open at.
const DEFAULT_TALENT_LEVEL: f32 = 10.0;

/// The tabs of a character's page, under its banner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharacterTab {
    /// The stats at each ascension, and what reaching one costs.
    Stats,
    /// The talents, at a talent level, and what one costs.
    Talents,
    Constellations,
}

impl CharacterTab {
    const ALL: [CharacterTab; 3] = [Self::Stats, Self::Talents, Self::Constellations];

    fn label(self) -> String {
        match self {
            Self::Stats => t!("archive-stats"),
            Self::Talents => t!("archive-talents"),
            Self::Constellations => t!("archive-constellations"),
        }
    }
}

impl CharactersView {
    pub fn new(
        session: Entity<Session>,
        open_planner: OpenPlanner,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let library = session.read(cx).library().clone();
        let search =
            cx.new(|cx| InputState::new(window, cx).placeholder(t!("archive-search-character")));
        let talent_level = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(f32::from(wish_core::archive::MAX_TALENT_LEVEL))
                .step(1.0)
                .default_value(DEFAULT_TALENT_LEVEL)
        });
        let sort_select =
            cx.new(|cx| PickerState::new(filters::character_sort_options(), Some(0), cx));
        let owned_level = cx.new(|cx| PickerState::new(level_options(&Level::steps()), None, cx));
        let held_weapon = cx.new(|cx| PickerState::new(Vec::new(), None, cx));
        let subscriptions = vec![
            cx.observe_in(&library, window, |this, _, window, cx| {
                // A change of language among others.
                let placeholder = t!("archive-search-character");
                filters::refresh_texts(
                    &this.sort_select,
                    filters::character_sort_options(),
                    &this.search,
                    placeholder,
                    window,
                    cx,
                );
                cx.notify()
            }),
            cx.observe(&session, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.subscribe(&sort_select, |this, _, event: &PickerEvent<Sort>, cx| {
                let PickerEvent::Confirm(sort) = event;
                this.sort = *sort;
                cx.notify();
            }),
            cx.subscribe(&talent_level, |_, _, _: &SliderEvent, cx| cx.notify()),
            cx.subscribe(
                &held_weapon,
                |this, _, event: &PickerEvent<Option<i64>>, cx| {
                    let PickerEvent::Confirm(copy) = event;
                    this.hold_weapon(*copy, cx);
                },
            ),
            cx.subscribe_in(
                &owned_level,
                window,
                |this, _, event: &PickerEvent<usize>, _, cx| {
                    let PickerEvent::Confirm(index) = event;
                    if let Some(level) = Level::steps().get(*index) {
                        this.set_owned_level(*level, cx);
                    }
                },
            ),
        ];
        Self {
            session,
            open_planner,
            library,
            search,
            elements: BTreeSet::new(),
            weapons: BTreeSet::new(),
            stars: BTreeSet::new(),
            favourites: false,
            status: model::Status::All,
            compact: false,
            sort: Sort::default(),
            sort_select,
            reversed: false,
            drawer: wish_ui::DrawerState::default(),
            drawer_focus: cx.focus_handle(),
            cards: CardRows::default(),
            hero: HeroHeight::default(),
            open: None,
            level_row: model::ascension_bounds().len() - 1,
            tab: CharacterTab::Stats,
            talent_level,
            owned_level,
            held_weapon,
            synced: None,
            _subscriptions: subscriptions,
        }
    }

    /// Back to the list.
    pub fn show_list(&mut self, cx: &mut Context<Self>) {
        self.open = None;
        cx.notify();
    }

    /// Opens `key`'s page.
    pub fn show_character(&mut self, key: &str, cx: &mut Context<Self>) {
        self.open = Some(key.to_owned());
        self.synced = None;
        cx.notify();
    }

    /// Shows tab `tab` of a character's page.
    pub fn show_tab(&mut self, tab: CharacterTab, cx: &mut Context<Self>) {
        self.tab = tab;
        cx.notify();
    }

    fn talent_level(&self, cx: &Context<Self>) -> u8 {
        self.talent_level.read(cx).value().end().round() as u8
    }

    fn toggle<T: Ord>(set: &mut BTreeSet<T>, value: T) {
        if !set.remove(&value) {
            set.insert(value);
        }
    }
}

impl Render for CharactersView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.open.clone() {
            Some(key) => self.render_character(&key, window, cx),
            None => self.render_list(window, cx),
        }
    }
}
