//! The list of characters: the filter bar ([`super::filters`]: search, the
//! filters in a sheet, the order), then two grids, as genshin-tracker
//! lists them: the characters the account owns ("Owned": level and
//! constellation on the card, a star for favourites, × to remove), then the
//! others, dimmed, with + to add them. A card's picture is the icon on its
//! rarity colour, the element in a corner, "New" on the latest release's.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, WeakEntity, Window, div, img,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::model::Rarity;
use wish_ui::IconName;
use wish_ui::ScrollExt as _;
use wish_ui::StyledExt as _;

use std::rc::Rc;

use super::super::card_rows::CardRows;
use super::super::filters::{self, FilterGroup, FilterOption};
use super::super::shared::{
    ItemCard, card_tip, corner_button, item_card, section_title, shown_on_hover,
};
use super::CharactersView;
use super::model::{self, CharacterCard, Filters, Status};
use crate::app::images::Images;
use wish_core::planner::PlannerData;
use wish_ui::format;
use wish_ui::{PageFrame, theme};

/// The elements in the game's order, as the filters show them.
const ELEMENTS: [&str; 7] = ["Pyro", "Hydro", "Anemo", "Electro", "Dendro", "Cryo", "Geo"];
const WEAPONS: [&str; 5] = ["Sword", "Claymore", "Polearm", "Bow", "Catalyst"];

impl CharactersView {
    pub(super) fn render_list(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let account = self.account(cx);
        let library = self.library.read(cx);
        let (planner, archive, images) = (
            library.planner().clone(),
            library.archive().clone(),
            library.images(cx).clone(),
        );
        let owned = library.owned(account).clone();
        let warning = library.game_data_warning().cloned();
        let query = self.search.read(cx).value().to_lowercase();
        let filters = Filters {
            query: &query,
            elements: &self.elements,
            weapons: &self.weapons,
            stars: &self.stars,
            favourites: self.favourites,
            status: self.status,
            sort: self.sort,
            reversed: self.reversed,
        };
        let filtered = filters.any();
        let list = model::list(&planner, &archive, &owned, &filters);
        let room = CardRows::room(window, cx).compact(self.compact);
        let cards = self.cards.clone();
        let (mine_count, other_count) = (list.mine.len(), list.others.len());
        let mine_cards = cards.grid("owned", mine_count, room, |ix| {
            self.card(&list.mine[ix], &planner, &images, cx)
        });
        let other_cards = cards.grid("others", other_count, room, |ix| {
            self.card(&list.others[ix], &planner, &images, cx)
        });

        let density = self.density_switch(cx).into_any_element();
        let theme = cx.theme();
        let view = cx.entity();
        let groups = self.filter_groups(view.downgrade(), cx);
        let clear = Self::clear_filters(&view);
        let toolbar = filters::filter_bar(
            &self.search,
            &self.sort_select,
            self.reversed,
            &groups,
            cx.listener(|this, _, window, cx| this.open_filters(window, cx)),
            cx.listener(|this, _, _, cx| {
                this.reversed = !this.reversed;
                cx.notify();
            }),
            clear,
            Some(density),
            cx,
        );

        let muted = theme.colors.muted;
        let body = div()
            .id("character-grid")
            .size_full()
            .overflow_y_scrollbar()
            .track_scroll(cards.scroll_handle())
            .child(
                div()
                    .v_flex()
                    .gap_4()
                    .px_6()
                    .pt_2()
                    .pb_6()
                    .children(warning.map(|warning| {
                        div()
                            .text_sm()
                            .text_color(theme.colors.warning.color)
                            .child(t!("archive-built-in-data", warning = warning.to_string()))
                    }))
                    .child(section_title(t!("archive-owned"), mine_count, cx))
                    .when(mine_count == 0, |this| {
                        this.child(div().text_sm().text_color(muted).child(if filtered {
                            t!("archive-no-owned-character-match")
                        } else {
                            t!("archive-owned-characters-help")
                        }))
                    })
                    .child(mine_cards)
                    .when(other_count > 0 || mine_count == 0, |this| {
                        this.child(div().pt_2().child(section_title(
                            t!("archive-not-owned"),
                            other_count,
                            cx,
                        )))
                    })
                    .child(other_cards)
                    .when(mine_count + other_count == 0, |this| {
                        this.child(
                            div()
                                .text_color(muted)
                                .child(t!("archive-no-character-match")),
                        )
                    }),
            );
        let page = PageFrame::new(t!("archive-characters"), body)
            .subtitle(t!(
                "archive-characters-subtitle",
                owned = list.owned,
                total = list.total
            ))
            .action(crate::features::imports::hoyolab_sync_button())
            .toolbar(toolbar)
            .body_scrolls();
        let drawer = (self.drawer != wish_ui::DrawerState::Closed).then(|| {
            let weak = view.downgrade();
            let close: filters::Handler = Rc::new(move |_, cx| {
                weak.update(cx, |this, cx| this.close_filters(cx)).ok();
            });
            filters::filter_drawer(
                self.drawer,
                &self.drawer_focus,
                self.filter_groups(view.downgrade(), cx),
                close,
                Self::clear_filters(&view),
                cx,
            )
        });
        div()
            .relative()
            .size_full()
            .child(page)
            .children(drawer)
            .into_any_element()
    }

    /// The list's filters, grouped as the sheet shows them: elements (with
    /// their icons), weapons, rarities, favourites.
    fn filter_groups(&self, view: WeakEntity<Self>, cx: &App) -> Vec<FilterGroup> {
        let this = self;
        let images = this.library.read(cx).images(cx).clone();
        let weak = view;
        let toggle = |change: Rc<dyn Fn(&mut Self)>| -> filters::Handler {
            let weak = weak.clone();
            Rc::new(move |_, cx| {
                weak.update(cx, |this, cx| {
                    change(this);
                    cx.notify();
                })
                .ok();
            })
        };
        let elements = ELEMENTS
            .iter()
            .map(|element| FilterOption {
                label: format::element(element).into(),
                icon: images.element(element),
                on: this.elements.contains(element),
                toggle: toggle(Rc::new(move |this| {
                    Self::toggle(&mut this.elements, *element)
                })),
            })
            .collect();
        let weapons = WEAPONS
            .iter()
            .map(|weapon| FilterOption {
                label: format::weapon_type(weapon).into(),
                icon: None,
                on: this.weapons.contains(weapon),
                toggle: toggle(Rc::new(move |this| {
                    Self::toggle(&mut this.weapons, *weapon)
                })),
            })
            .collect();
        let stars = [5u8, 4]
            .into_iter()
            .map(|stars| FilterOption {
                label: format!("{stars}★").into(),
                icon: None,
                on: this.stars.contains(&stars),
                toggle: toggle(Rc::new(move |this| Self::toggle(&mut this.stars, stars))),
            })
            .collect();
        // What the account owns, or not: one at most, a click on the one on
        // turning it off.
        let status = |status: Status, label: String| FilterOption {
            label: label.into(),
            icon: None,
            on: this.status == status,
            toggle: toggle(Rc::new(move |this| {
                this.status = if this.status == status {
                    Status::All
                } else {
                    status
                };
            })),
        };
        let collection = vec![
            status(Status::Owned, t!("archive-owned")),
            status(Status::NotOwned, t!("archive-not-owned")),
            FilterOption {
                label: t!("archive-favourites").into(),
                icon: None,
                on: this.favourites,
                toggle: toggle(Rc::new(|this| this.favourites = !this.favourites)),
            },
        ];
        vec![
            FilterGroup {
                title: t!("archive-group-element"),
                options: elements,
            },
            FilterGroup {
                title: t!("archive-group-weapon"),
                options: weapons,
            },
            FilterGroup {
                title: t!("archive-group-rarity"),
                options: stars,
            },
            FilterGroup {
                title: t!("archive-group-collection"),
                options: collection,
            },
        ]
    }

    /// Turns every filter off.
    fn clear_filters(view: &Entity<Self>) -> filters::Handler {
        let weak = view.downgrade();
        Rc::new(move |_, cx| {
            weak.update(cx, |this, cx| {
                this.elements.clear();
                this.weapons.clear();
                this.stars.clear();
                this.favourites = false;
                this.status = Status::All;
                cx.notify();
            })
            .ok();
        })
    }

    /// Shows the cards compact, or not.
    pub(crate) fn set_compact(&mut self, compact: bool, cx: &mut Context<Self>) {
        self.compact = compact;
        cx.notify();
    }

    /// The cards' size: comfortable (the archive's), or compact, more a row.
    fn density_switch(&self, cx: &mut Context<Self>) -> wish_ui::Segmented {
        wish_ui::Segmented::new("density")
            .option(t!("archive-density-comfortable"))
            .option(t!("archive-density-compact"))
            .selected(usize::from(self.compact))
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                this.compact = *ix == 1;
                cx.notify();
            }))
    }

    /// Opens the filter drawer, with the keyboard in it (Escape closes it).
    pub(crate) fn open_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drawer = wish_ui::DrawerState::Open;
        self.drawer_focus.focus(window, cx);
        cx.notify();
    }

    /// Slides the filter drawer out, then forgets it.
    fn close_filters(&mut self, cx: &mut Context<Self>) {
        if self.drawer != wish_ui::DrawerState::Open {
            return;
        }
        self.drawer = wish_ui::DrawerState::Closing;
        cx.notify();
        let slide = wish_ui::drawer_slide(cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(slide).await;
            this.update(cx, |this, cx| {
                if this.drawer == wish_ui::DrawerState::Closing {
                    this.drawer = wish_ui::DrawerState::Closed;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// A character's card: its picture with what the account has on it, its
    /// name; the corner buttons add, remove or mark it as a favourite.
    fn card(
        &self,
        character: &CharacterCard,
        planner: &PlannerData,
        images: &Images,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (key, name) = (character.key.clone(), character.name.clone());
        let owned = character.owned.clone();
        let corner = match &owned {
            Some((_, favourite)) => {
                let favourite = *favourite;
                let gold = theme::rarity(Rarity::Five, cx);
                let star = corner_button(
                    format!("favourite-{key}"),
                    if favourite {
                        IconName::StarFill
                    } else {
                        IconName::Star
                    },
                    if favourite {
                        t!("archive-remove-favourite")
                    } else {
                        t!("archive-add-favourite")
                    },
                    cx,
                )
                .when(favourite, |this| this.text_color(gold))
                .on_click(cx.listener({
                    let key = key.clone();
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_favourite(&key, cx);
                    }
                }));
                let remove = corner_button(
                    format!("disown-{key}"),
                    IconName::Close,
                    t!("archive-remove"),
                    cx,
                )
                .on_click(cx.listener({
                    let (key, name) = (key.clone(), name.clone());
                    move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.confirm_disown(key.clone(), name.clone(), window, cx);
                    }
                }));
                // Out of the picture's way until the card is hovered (or the
                // keyboard is in them); a favourite's star stays.
                let (star_focus, remove_focus) = (cx.focus_handle(), cx.focus_handle());
                div()
                    .h_flex()
                    .gap_1()
                    .map(|this| {
                        if favourite {
                            this.child(star)
                        } else {
                            this.child(shown_on_hover(star, &star_focus))
                        }
                    })
                    .child(shown_on_hover(remove, &remove_focus))
            }
            None => div().child(
                corner_button(
                    format!("own-{key}"),
                    IconName::Plus,
                    t!("archive-add-character"),
                    cx,
                )
                .on_click(cx.listener({
                    let (key, name) = (key.clone(), name.clone());
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.own(key.clone(), name.clone(), cx);
                    }
                })),
            ),
        };
        let element = (images.element(&character.element))
            .map(|icon| img(icon).size_full().into_any_element());
        item_card(
            ItemCard {
                id: SharedString::from(format!("character-{key}")),
                icon: planner.character(&key).and_then(|c| images.character(c)),
                rarity: character.rarity,
                owned: owned.is_some(),
                name,
                label: character.label(),
                top_left: element,
                corner: Some(corner.into_any_element()),
                summary: owned.map(|(summary, _)| summary),
                new: character.new,
                compact: self.compact,
            },
            cx,
        )
        // The whole name, for one the strip cuts, and whether it is new.
        .tooltip(card_tip(&character.name, character.new))
        .on_click(cx.listener(move |this, _, _, cx| this.show_character(&key, cx)))
        .into_any_element()
    }
}
