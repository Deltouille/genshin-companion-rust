//! The sidebar, as HeroUI Pro's AppLayout draws its default one: the whole
//! window's height along its left edge, a hairline at its right, but on the
//! surfaces' colour (the grey of the cards in the dark theme, as the floating
//! one had it); it holds the app's name, the Overview, one group per feature (the wish counter: one page per banner
//! type; the archive: the characters, weapons and resources; the planner;
//! the chronicle), then Import, Settings and Credits.
//!
//! Folded ([`Shell::toggle_sidebar`]), it is a rail of icons: each entry its
//! icon in a square with its name in a tooltip, a feature's icon opening a
//! menu of its pages; the app's name is left out. Its width
//! slides between the two in 200 ms, unless the system asks for less motion.
//!
//! Its own column, kept from before HeroGPUI: the entries are HeroUI Pro's,
//! 36 px high ([`NavItem`]s), with the groups, the rail and its menus.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Context, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, Styled as _, div, ease_out_quint,
    prelude::FluentBuilder as _, px, rems,
};
use herogpui::theme::ActiveTheme as _;
use herogpui::{Popover, PopoverPlacement};
use wish_ui::ScrollExt as _;
use wish_ui::StyledExt as _;
use wish_ui::{Icon, IconName};
use wish_ui::{NavGroup, NavItem, nav_button, nav_icon};

use super::{ArchivePage, ChroniclePage, Feature, Page, RAIL_REMS, SIDEBAR_REMS, Shell, WishPage};
use crate::APP_TITLE;

/// The features, in the sidebar's order.
const FEATURES: [Feature; 4] = [
    Feature::Wishes,
    Feature::Archive,
    Feature::Planner,
    Feature::Chronicle,
];

/// How long the sidebar takes to fold or unfold (HeroUI's 200 ms).
const SLIDE: Duration = Duration::from_millis(200);

/// One of a feature's pages in the sidebar: its element id, its name and
/// where it goes.
struct NavPage {
    id: SharedString,
    label: SharedString,
    page: Page,
}

/// A feature's name in the sidebar and the breadcrumbs.
pub(super) fn feature_label(feature: Feature) -> SharedString {
    match feature {
        Feature::Wishes => t!("app-nav-wishes"),
        Feature::Archive => t!("app-nav-archive"),
        Feature::Planner => t!("app-nav-planner"),
        Feature::Chronicle => t!("app-nav-chronicle"),
    }
    .into()
}

/// A feature's icon.
pub(super) fn feature_icon(feature: Feature) -> Icon {
    match feature {
        Feature::Wishes => Icon::new(wish_ui::IconName::Gem),
        Feature::Archive => Icon::new(IconName::BookOpen),
        Feature::Planner => Icon::new(wish_ui::IconName::Calculator),
        Feature::Chronicle => Icon::new(wish_ui::IconName::BookMarked),
    }
}

impl Shell {
    /// A page's name in the sidebar and the breadcrumbs.
    pub(super) fn page_label(page: Page) -> SharedString {
        match page {
            Page::Overview(_) => t!("app-nav-overview").into(),
            Page::Wishes(WishPage::History(pool)) => pool.short_name().into(),
            Page::Archive(ArchivePage::Characters) => t!("app-nav-characters").into(),
            Page::Archive(ArchivePage::Weapons) => t!("app-nav-weapons").into(),
            Page::Archive(ArchivePage::Resources) => t!("app-nav-resources").into(),
            Page::Planner => t!("app-nav-ascension").into(),
            Page::Chronicle(ChroniclePage::Abyss) => t!("app-nav-abyss").into(),
            Page::Chronicle(ChroniclePage::Theater) => t!("app-nav-theater").into(),
            Page::Chronicle(ChroniclePage::Diary) => t!("app-nav-diary").into(),
            Page::Imports => t!("app-nav-import").into(),
            Page::Settings => t!("app-nav-settings").into(),
            Page::Credits => t!("app-nav-credits").into(),
        }
    }

    /// A feature's pages: the wish counter's banner types with wishes, the
    /// other features' fixed pages.
    fn feature_pages(&self, feature: Feature, cx: &App) -> Vec<NavPage> {
        let page = |id: &str, page: Page| NavPage {
            id: SharedString::from(format!("nav-{id}")),
            label: Self::page_label(page),
            page,
        };
        match feature {
            Feature::Wishes => self
                .pools(cx)
                .into_iter()
                .map(|pool| page(pool.as_str(), Page::Wishes(WishPage::History(pool))))
                .collect(),
            Feature::Archive => vec![
                page("characters", Page::Archive(ArchivePage::Characters)),
                page("weapons", Page::Archive(ArchivePage::Weapons)),
                page("resources", Page::Archive(ArchivePage::Resources)),
            ],
            Feature::Planner => vec![page("ascension", Page::Planner)],
            Feature::Chronicle => vec![
                page("abyss", Page::Chronicle(ChroniclePage::Abyss)),
                page("theater", Page::Chronicle(ChroniclePage::Theater)),
                page("diary", Page::Chronicle(ChroniclePage::Diary)),
            ],
        }
    }

    pub(super) fn render_sidebar(&self, collapsed: bool, cx: &mut Context<Self>) -> AnyElement {
        // An entry of the app's own: an icon and a name, or its icon alone in
        // the rail.
        let entry = |id: &str, page: Page, icon: Icon, cx: &mut Context<Self>| {
            NavItem::new(
                SharedString::from(format!("nav-{id}")),
                Self::page_label(page),
                icon,
            )
            .active(self.page == page)
            .rail(collapsed)
            .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
        };

        // The app's home, above the features; it opens on the tab last shown.
        let overview = NavItem::new(
            "nav-overview",
            t!("app-nav-overview"),
            Icon::new(IconName::LayoutDashboard),
        )
        .active(matches!(self.page, Page::Overview(_)))
        .rail(collapsed)
        .on_click(cx.listener(|this, _, _, cx| this.open_overview(cx)));
        let groups: Vec<AnyElement> = FEATURES
            .into_iter()
            .map(|feature| {
                if collapsed {
                    self.rail_group(feature, cx)
                } else {
                    self.group(feature, cx)
                }
            })
            .collect();
        let footer = [
            entry(
                "imports",
                Page::Imports,
                Icon::new(wish_ui::IconName::Import),
                cx,
            ),
            entry(
                "settings",
                Page::Settings,
                Icon::new(IconName::Settings),
                cx,
            ),
            entry("credits", Page::Credits, Icon::new(IconName::Info), cx),
        ];

        let theme = cx.theme();
        // The head, as HeroUI's sidebar header: the app's mark, a 24 px
        // square of the accent with its initial, 12 px from its name. In the
        // rail, the mark alone.
        let mark = div()
            .size_6()
            .flex_shrink_0()
            .h_flex()
            .justify_center()
            .rounded(px(6.))
            .bg(theme.colors.accent.color)
            .text_sm()
            .font_weight(FontWeight::BOLD)
            .text_color(theme.colors.accent.foreground)
            .child("G");
        let brand = div()
            .h_flex()
            .gap_3()
            .py_2()
            .map(|this| {
                if collapsed {
                    this.justify_center()
                } else {
                    this.px_1()
                }
            })
            .child(mark)
            .when(!collapsed, |this| {
                this.child(
                    div()
                        .min_w_0()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.colors.foreground)
                        .truncate()
                        .child(APP_TITLE),
                )
            });
        let head = div()
            .v_flex()
            .gap_2()
            .pt_4()
            .pb_2()
            .map(|this| {
                if collapsed {
                    this.px(px(6.))
                } else {
                    this.px_4()
                }
            })
            .child(brand);
        // A column of entries, 2 px apart as HeroUI's menu rows: 12 px in
        // from the sides, or centred in the rail (6 px in).
        let column = |entries: Vec<AnyElement>| {
            div()
                .v_flex()
                .gap_0p5()
                .map(|this| {
                    if collapsed {
                        this.items_center().px(px(6.))
                    } else {
                        this.px_3()
                    }
                })
                .children(entries)
        };
        let mut pages = vec![overview.into_any_element()];
        pages.extend(groups);

        let (from, to) = if collapsed {
            (SIDEBAR_REMS, RAIL_REMS)
        } else {
            (RAIL_REMS, SIDEBAR_REMS)
        };
        let panel = div()
            .id("sidebar")
            .v_flex()
            .h_full()
            .flex_shrink_0()
            .w(rems(to))
            .overflow_hidden()
            // HeroUI's default sidebar, set apart by a hairline at its right
            // edge (`sidebar.border`), on the surfaces' colour (`sidebar`).
            .bg(theme.colors.surface.background)
            .text_color(theme.colors.foreground)
            .border_r_1()
            .border_color(wish_ui::theme::palette(cx).sidebar_edge)
            .child(head)
            .child(
                div()
                    .id("sidebar-pages")
                    .flex_1()
                    .min_h_0()
                    .py_1()
                    .overflow_y_scrollbar()
                    .child(column(pages)),
            )
            .child(
                div()
                    .pt_2()
                    .pb_4()
                    .child(column(footer.map(IntoElement::into_any_element).into())),
            );
        // The width slides once the user folds or unfolds it, not when the
        // window opens; at once when the system asks for less motion.
        if self.sidebar_toggles > 0 && !cx.reduce_motion() {
            panel
                .with_animation(
                    ("sidebar-width", self.sidebar_toggles),
                    Animation::new(SLIDE).with_easing(ease_out_quint()),
                    move |this, delta| this.w(rems(from + (to - from) * delta)),
                )
                .into_any_element()
        } else {
            panel.into_any_element()
        }
    }

    /// A feature in the unfolded sidebar: its header folds or unfolds its
    /// pages, and opens none.
    fn group(&self, feature: Feature, cx: &mut Context<Self>) -> AnyElement {
        let items = self
            .feature_pages(feature, cx)
            .into_iter()
            .map(|NavPage { id, label, page }| {
                NavItem::nested(id, label)
                    .active(self.page == page)
                    .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
            })
            .collect::<Vec<_>>();
        NavGroup::new(
            SharedString::from(format!("nav-group-{feature:?}")),
            feature_label(feature),
            feature_icon(feature),
        )
        .current(self.page.feature() == Some(feature))
        .expanded(!self.collapsed.contains(&feature))
        .items(items)
        .on_click(cx.listener(move |this, _, _, cx| this.toggle_group(feature, cx)))
        .into_any_element()
    }

    /// A feature in the rail: its icon, which opens a menu of its pages beside
    /// it, its name in a tooltip and over the menu.
    fn rail_group(&self, feature: Feature, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let current = self.page.feature() == Some(feature);
        let (fill, text) = if current {
            (theme.colors.default.color, theme.colors.default.foreground)
        } else {
            (gpui::transparent_black(), theme.colors.foreground)
        };
        let round = wish_ui::theme::inner_radius(cx);
        let muted = theme.colors.muted;
        let icon_color = if current { text } else { muted };
        let label = feature_label(feature);
        let id = SharedString::from(format!("rail-{feature:?}"));
        let trigger = nav_button(id.clone(), text, cx)
            .size_9()
            .rounded(round)
            .accessibility_label(label.clone())
            .tooltip(label.clone())
            .child(
                div()
                    .size_full()
                    .h_flex()
                    .justify_center()
                    .child(nav_icon(feature_icon(feature), icon_color)),
            );
        let pages = self.feature_pages(feature, cx);
        let (shell, shown) = (cx.entity().downgrade(), self.page);
        let open = self.open_menu.as_ref() == Some(&id);
        let menu = {
            div()
                .v_flex()
                .gap_0p5()
                .w(rems(13.))
                .child(
                    div()
                        .px_3()
                        .py_1()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted)
                        .child(label.clone()),
                )
                .children(pages.iter().map(|NavPage { id, label, page }| {
                    let (page, shell) = (*page, shell.clone());
                    NavItem::nested(id.clone(), label.clone())
                        .unindented()
                        .active(shown == page)
                        .on_click(move |_, _, cx| {
                            shell
                                .update(cx, |shell, cx| {
                                    shell.open_menu = None;
                                    shell.navigate(page, cx);
                                })
                                .ok();
                        })
                }))
        };
        div()
            .size_9()
            .flex_shrink_0()
            .rounded(round)
            .bg(fill)
            .child(
                Popover::new(trigger)
                    .id(id.clone())
                    .is_open(open)
                    .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                        this.open_menu = open.then(|| id.clone());
                        cx.notify();
                    }))
                    .placement(PopoverPlacement::Right)
                    .offset(px(12.))
                    .padding(px(6.))
                    .radius(wish_ui::theme::surface_radius(cx))
                    .child(menu),
            )
            .into_any_element()
    }
}
