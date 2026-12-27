//! The main window, laid out as HeroUI Pro's AppLayout with its default
//! sidebar: the sidebar along the window's left edge, which folds to a rail
//! of icons (its toggle in the navbar, or Ctrl+B / ⌘B); beside it the navbar
//! and the current page.
//!
//! [`Shell`] assembles the window and routes between pages; it holds no page
//! logic. See the crate docs for how data flows between the shell, the
//! [`Session`], the [`Library`] and the pages. Its parts:
//!
//! - `page`: the destinations ([`Page`], [`Feature`] and each feature's page
//!   enum);
//! - `navigation`: moving between pages;
//! - `account`: the account menu and Switch Account;
//! - `dialogs`: the dialogs opened from outside their page (the menu's
//!   commands, the screenshot tool, one page asking another);
//! - `sidebar`: the sidebar, unfolded or as a rail;
//! - `navbar`: the bar over the page: the sidebar's toggle, where the
//!   page is (its breadcrumbs) and the account menu.

mod account;
mod dialogs;
mod navbar;
mod navigation;
mod page;
mod sidebar;

pub use page::{ArchivePage, ChroniclePage, Feature, OverviewTab, Page, WishPage};

use std::collections::HashSet;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, FocusHandle, FontWeight, Global,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, SharedString, Styled as _,
    Subscription, Window, actions, deferred, div,
};
use herogpui::theme::ActiveTheme as _;
use wish_ui::StyledExt as _;

use crate::app::library::{Library, LoadState};
use crate::app::{Notices, Session};
use crate::features::archive::{
    CharactersView, EditMaterial, OpenPlanner, ResourcesView, WeaponsView,
};
use crate::features::chronicle::ChronicleView;
use crate::features::credits::Credits;
use crate::features::imports::Imports;
use crate::features::overview::{MonthlyPeriod, Overview};
use crate::features::planner::PlannerView;
use crate::features::settings::SettingsPage;
use crate::features::wishes::history::HistoryView;
use crate::features::wishes::import::ImportFlow;
use wish_ui::button;

/// The sidebar's width unfolded, in rems (HeroUI's 240 px).
pub(crate) const SIDEBAR_REMS: f32 = 15.;
/// The sidebar's width folded to a rail of icons, in rems (HeroUI's 48 px).
pub(crate) const RAIL_REMS: f32 = 3.;
/// A page's side padding (`px_6`, both sides), in rems: with the sidebar,
/// what a page's content does not get of the window's width.
pub(crate) const PAGE_PADDING_REMS: f32 = 3.;

/// When the messages (snackbars) paint among the window's deferred layers:
/// after HeroGPUI's dialogs, lists and menus (0) and tooltips (10), so a
/// message stays readable whatever is open.
const NOTICES_PRIORITY: usize = 50;

/// What the sidebar takes of the window's width, in rems. The shell sets it
/// as it draws; the pages read it through
/// [`content_width`] and [`sidebar_room`].
#[derive(Clone, Copy, PartialEq)]
struct SidebarRoom(f32);

impl Global for SidebarRoom {}

/// The room the sidebar takes, folded or not, in rems.
fn room(collapsed: bool) -> f32 {
    if collapsed { RAIL_REMS } else { SIDEBAR_REMS }
}

/// What the sidebar takes of the window's width, in rems.
pub(crate) fn sidebar_room(cx: &App) -> f32 {
    cx.try_global::<SidebarRoom>()
        .map_or_else(|| room(false), |room| room.0)
}

/// The width a page's content has in `window`, beside the sidebar as it is.
pub(crate) fn content_width(window: &Window, cx: &App) -> gpui::Pixels {
    window.viewport_size().width - window.rem_size() * (sidebar_room(cx) + PAGE_PADDING_REMS)
}

actions!(
    genshin_companion,
    [
        ImportFile,
        ImportFromGame,
        SyncFromHoyolab,
        ImportGood,
        ToggleSidebar,
        Quit
    ]
);

/// The window: sidebar, routing, and the pages it switches between.
///
/// The pages with state of their own (the wish history, the planner, the
/// archive's three lists, the chronicle, settings) and the import flow are entities created
/// once here and kept, so their state survives switching pages. The stateless
/// ones (the overview, the Import page, credits) are built on each render from
/// the library and the session.
pub struct Shell {
    library: Entity<Library>,
    session: Entity<Session>,
    page: Page,
    /// The overview's tab last shown, which its sidebar entry opens again.
    overview_tab: OverviewTab,
    /// How far back the overview's chart of wishes per month goes.
    overview_period: MonthlyPeriod,
    /// Feature groups the user folded in the sidebar.
    collapsed: HashSet<Feature>,
    /// How many times the sidebar was folded or unfolded since the window
    /// opened: its width animates from the second state to the next, never
    /// when the window opens.
    sidebar_toggles: usize,
    history: Entity<HistoryView>,
    archive: Entity<CharactersView>,
    weapons: Entity<WeaponsView>,
    planner: Entity<PlannerView>,
    resources: Entity<ResourcesView>,
    chronicle: Entity<ChronicleView>,
    settings: Entity<SettingsPage>,
    import: Entity<ImportFlow>,
    /// Messages about work done in the background, drawn over everything.
    notices: Entity<Notices>,
    /// The menu open over the window (the account's, a folded group's), by
    /// its popover's id.
    open_menu: Option<SharedString>,
    focus_handle: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl Shell {
    pub fn new(library: Entity<Library>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let session = cx.new(|cx| Session::new(library.clone(), cx));
        let history = cx.new(|cx| HistoryView::new(session.clone(), window, cx));
        // A character's page leads to the planner when it is planned.
        let to_planner = cx.weak_entity();
        let open_planner: OpenPlanner = std::rc::Rc::new(move |_, cx| {
            to_planner
                .update(cx, |shell, cx| shell.navigate(Page::Planner, cx))
                .ok();
        });
        let archive = cx.new(|cx| CharactersView::new(session.clone(), open_planner, window, cx));
        let weapons = cx.new(|cx| WeaponsView::new(session.clone(), window, cx));
        let planner = cx.new(|cx| PlannerView::new(session.clone(), window, cx));
        // A material's count is set in the planner's inventory dialog, over
        // the materials' page, without the plan.
        let shell = cx.weak_entity();
        let edit: EditMaterial = std::rc::Rc::new(move |id, window, cx| {
            shell
                .update(cx, |shell, cx| shell.edit_material(id, window, cx))
                .ok();
        });
        let resources = cx.new(|cx| ResourcesView::new(session.clone(), edit, window, cx));
        let chronicle = cx.new(|cx| ChronicleView::new(session.clone(), window, cx));
        let settings = cx.new(|cx| SettingsPage::new(session.clone(), cx));
        let import = cx.new(|cx| ImportFlow::new(session.clone(), cx));
        let notices = Notices::new(cx);
        let image_service = library.read(cx).image_service().clone();
        wish_ui::theme::follow_system(window, cx);
        let subscriptions = vec![
            // An image arrived: the window draws it, wherever a page or a
            // dialog shows it. Only a redraw: the library's observers, which
            // rebuild tables and sliders, aren't woken.
            cx.observe(&image_service, |_, _, cx| cx.notify()),
            // New data, another account, or its data changed: the page and
            // the account menu follow.
            cx.observe(&library, |this, _, cx| this.follow_account(cx)),
            cx.observe(&session, |this, _, cx| this.follow_account(cx)),
        ];
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let mut shell = Self {
            library,
            session,
            page: Page::Overview(OverviewTab::Wishes),
            overview_tab: OverviewTab::Wishes,
            overview_period: MonthlyPeriod::default(),
            collapsed: HashSet::new(),
            sidebar_toggles: 0,
            history,
            archive,
            weapons,
            planner,
            resources,
            chronicle,
            settings,
            import,
            notices,
            open_menu: None,
            focus_handle,
            _subscriptions: subscriptions,
        };
        shell.follow_account(cx);
        shell
    }

    /// The page currently shown.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Whether the sidebar is folded to a rail of icons (a setting, kept in
    /// `settings.json`).
    pub fn is_sidebar_collapsed(&self, cx: &App) -> bool {
        self.library.read(cx).settings(cx).sidebar_collapsed
    }

    /// Folds the sidebar to a rail of icons, or unfolds it, and saves the
    /// choice.
    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        let collapsed = !self.is_sidebar_collapsed(cx);
        let preferences = self.library.read(cx).preferences().clone();
        let task = preferences.update(cx, |preferences, cx| {
            preferences.set_sidebar_collapsed(collapsed, cx)
        });
        crate::app::notices::report(task, t!("settings-save-failed"), cx);
        self.sidebar_toggles += 1;
        cx.notify();
    }

    /// Whether the user folded `feature`'s group in the sidebar.
    pub fn is_folded(&self, feature: Feature) -> bool {
        self.collapsed.contains(&feature)
    }

    /// The selected account and the flow in progress.
    pub fn session(&self) -> &Entity<Session> {
        &self.session
    }

    /// The window's messages (snackbars), for the screenshot tool and tests.
    pub fn notices(&self) -> &Entity<Notices> {
        &self.notices
    }

    fn render_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match self.library.read(cx).state() {
            LoadState::Loading => {
                return centered(
                    div()
                        .h_flex()
                        .gap_2()
                        .text_color(cx.theme().colors.muted)
                        .child(wish_ui::spinner())
                        .child(t!("app-opening")),
                )
                .into_any_element();
            }
            LoadState::Failed(message) => return self.render_failure(message.clone(), cx),
            LoadState::Ready => {}
        }
        match self.page {
            Page::Settings => self.settings.clone().into_any_element(),
            Page::Credits => Credits.into_any_element(),
            Page::Imports => Imports::new(self.library.read(cx).is_busy()).into_any_element(),
            Page::Wishes(WishPage::History(_)) => self.history.clone().into_any_element(),
            Page::Archive(ArchivePage::Characters) => self.archive.clone().into_any_element(),
            Page::Archive(ArchivePage::Weapons) => self.weapons.clone().into_any_element(),
            Page::Archive(ArchivePage::Resources) => self.resources.clone().into_any_element(),
            Page::Planner => self.planner.clone().into_any_element(),
            Page::Chronicle(_) => self.chronicle.clone().into_any_element(),
            Page::Overview(tab) => self.render_overview(tab, cx),
        }
    }

    /// The overview, built from the library and the session; its links come
    /// back here as navigation.
    fn render_overview(&self, tab: OverviewTab, cx: &mut Context<Self>) -> AnyElement {
        let shell = cx.entity().downgrade();
        let (to_weapon, to_period, to_details) = (shell.clone(), shell.clone(), shell.clone());
        let session = self.session.read(cx);
        let (account, summary) = (session.account(), session.summary(cx).cloned());
        let library = self.library.read(cx);
        Overview {
            tab,
            summary,
            owned: library.owned(account).clone(),
            data: library.data().cloned(),
            planner: library.planner().clone(),
            archive: library.archive().clone(),
            resin: library.settings(cx).resin.clone(),
            images: library.images(cx).clone(),
            manual_counting: library.settings(cx).manual_counting,
            busy: library.is_busy(),
            period: self.overview_period,
            on_navigate: Rc::new(move |page, _, cx| {
                shell.update(cx, |shell, cx| shell.navigate(page, cx)).ok();
            }),
            on_open_weapon: Rc::new(move |key, _, cx| {
                to_weapon
                    .update(cx, |shell, cx| shell.open_weapon(key, cx))
                    .ok();
            }),
            on_period: Rc::new(move |period, _, cx| {
                to_period
                    .update(cx, |shell, cx| {
                        shell.overview_period = period;
                        cx.notify();
                    })
                    .ok();
            }),
            // A banner type in detail: its history page, on its figures.
            on_details: Rc::new(move |pool, _, cx| {
                to_details
                    .update(cx, |shell, cx| {
                        shell.navigate(Page::Wishes(WishPage::History(pool)), cx);
                        shell.show_history_tab(crate::HistoryTab::Stats, cx);
                    })
                    .ok();
            }),
        }
        .into_any_element()
    }

    fn render_failure(&self, message: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let folder = self.library.read(cx).paths().root().to_path_buf();
        centered(
            div()
                .v_flex()
                .gap_3()
                .max_w_128()
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(t!("app-open-failed")),
                )
                .child(div().text_sm().child(message))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().colors.muted)
                        .child(t!(
                            "app-open-failed-help",
                            folder = folder.display().to_string()
                        )),
                )
                .child(
                    div().child(
                        button("show-data-folder")
                            .label(t!("app-show-data-folder"))
                            .on_click(move |_, _, cx| cx.reveal_path(&folder)),
                    ),
                ),
        )
        .into_any_element()
    }
}

impl Shell {
    /// The window's root around `shell`: the dialogs over it, and its menu
    /// commands handled for the whole window, so the menu bar reaches the shell
    /// wherever the keyboard is (`wish_ui::Root::on_window_action`).
    pub fn window_root(
        shell: Entity<Shell>,
        window: &mut Window,
        cx: &mut Context<wish_ui::Root>,
    ) -> wish_ui::Root {
        let forward = |run: fn(&mut Shell, &mut Window, &mut Context<Shell>)| {
            let shell = shell.downgrade();
            move |window: &mut Window, cx: &mut App| {
                shell.update(cx, |shell, cx| run(shell, window, cx)).ok();
            }
        };
        let (file, game, hoyolab, good, sidebar) = (
            forward(|shell, window, cx| shell.import_file(&ImportFile, window, cx)),
            forward(|shell, window, cx| shell.import_from_game(&ImportFromGame, window, cx)),
            forward(|shell, window, cx| shell.sync_from_hoyolab(&SyncFromHoyolab, window, cx)),
            forward(|shell, window, cx| shell.import_good(&ImportGood, window, cx)),
            forward(|shell, _, cx| shell.toggle_sidebar(cx)),
        );
        wish_ui::Root::new(shell, window, cx)
            .on_window_action(move |_: &ImportFile, window, cx| file(window, cx))
            .on_window_action(move |_: &ImportFromGame, window, cx| game(window, cx))
            .on_window_action(move |_: &SyncFromHoyolab, window, cx| hoyolab(window, cx))
            .on_window_action(move |_: &ImportGood, window, cx| good(window, cx))
            .on_window_action(move |_: &ToggleSidebar, window, cx| sidebar(window, cx))
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let collapsed = self.is_sidebar_collapsed(cx);
        // The pages size their columns from the room the sidebar leaves.
        let taken = SidebarRoom(room(collapsed));
        if cx.try_global::<SidebarRoom>() != Some(&taken) {
            cx.set_global(taken);
        }
        let sidebar = self.render_sidebar(collapsed, cx);
        let navbar = self.render_navbar(collapsed, window, cx);
        let page = self.render_page(cx);
        let theme = cx.theme();
        div()
            .h_flex()
            .items_stretch()
            .size_full()
            .bg(theme.colors.background)
            .text_color(theme.colors.foreground)
            .track_focus(&self.focus_handle)
            .key_context("Shell")
            // Commands that work from any page and from the menu; the import
            // flow carries them out.
            .on_action(cx.listener(Self::import_file))
            .on_action(cx.listener(Self::import_from_game))
            .on_action(cx.listener(Self::sync_from_hoyolab))
            .on_action(cx.listener(Self::import_good))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .child(sidebar)
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(navbar)
                    .child(div().flex_1().min_h_0().child(page)),
            )
            // Deferred, after the rest of the window and the dialogs, so a
            // message stays visible over a dialog.
            .child(deferred(self.notices.clone()).with_priority(NOTICES_PRIORITY))
    }
}

fn centered(content: impl IntoElement) -> impl IntoElement {
    div()
        .size_full()
        .h_flex()
        .justify_center()
        .p_6()
        .child(content)
}
