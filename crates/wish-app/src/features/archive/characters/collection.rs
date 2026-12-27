//! What the selected account owns, on the character pages: adding and
//! removing a character, marking a favourite, and the banner's "My character"
//! (level, constellation, talents, weapon). Every change saves at once; a removal
//! asks first, since it forgets what was entered.

use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, ParentElement as _, Styled as _,
    Window, div, rems,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::collection::{MAX_CONSTELLATION, MAX_TALENT, OwnedCharacter};
use wish_core::model::AccountId;
use wish_core::planner::Level;
use wish_ui::IconName;
use wish_ui::StyledExt as _;

use super::CharactersView;
use crate::app::notices::{report, report_outcome};
use gpui::prelude::FluentBuilder as _;
use wish_ui::{PickerItem, Segmented, button, confirm_destructive, icon_button, picker};

impl CharactersView {
    /// The account whose characters are shown: the account menu's.
    pub(super) fn account(&self, cx: &App) -> Option<AccountId> {
        self.session.read(cx).account()
    }

    /// What the account entered for character `key`, if it owns it.
    pub(super) fn owned_character(&self, key: &str, cx: &App) -> Option<OwnedCharacter> {
        let library = self.library.read(cx);
        library.owned(self.account(cx)).character(key).cloned()
    }

    /// Adds `key` to the account's characters, at level 1.
    pub(super) fn own(&mut self, key: String, name: String, cx: &mut App) {
        let account = self.account(cx);
        let task = self.library.update(cx, |library, cx| {
            library.save_owned_character(account, OwnedCharacter::new(key), cx)
        });
        report_outcome(
            task,
            t!("archive-not-added", name = name.as_str()),
            move |()| t!("archive-character-owned", name = name.as_str()),
            cx,
        );
    }

    /// Saves what changed on an owned character.
    pub(super) fn save_owned(&mut self, character: OwnedCharacter, cx: &mut App) {
        let account = self.account(cx);
        let task = self.library.update(cx, |library, cx| {
            library.save_owned_character(account, character, cx)
        });
        report_characters(task, cx);
    }

    /// Marks or unmarks `key` as a favourite.
    pub(super) fn toggle_favourite(&mut self, key: &str, cx: &mut App) {
        if let Some(mut character) = self.owned_character(key, cx) {
            character.favourite = !character.favourite;
            self.save_owned(character, cx);
        }
    }

    /// The level picked on the open character's page.
    pub(super) fn set_owned_level(&mut self, level: Level, cx: &mut Context<Self>) {
        let Some(key) = self.open.clone() else { return };
        if let Some(mut character) = self.owned_character(&key, cx)
            && character.level != level
        {
            character.level = level;
            self.synced = Some((key, Some(level)));
            self.save_owned(character, cx);
        }
    }

    /// The open character takes copy `copy` (from whoever held it, as the
    /// weapon's page does), or holds none.
    pub(super) fn hold_weapon(&mut self, copy: Option<i64>, cx: &mut Context<Self>) {
        let (Some(key), Some(account)) = (self.open.clone(), self.account(cx)) else {
            return;
        };
        let owned = self.library.read(cx).owned(Some(account));
        let change = match copy {
            Some(id) => (owned.weapons.iter().find(|w| w.id == id))
                .filter(|w| w.holder.as_deref() != Some(key.as_str()))
                .cloned()
                .map(|mut weapon| {
                    weapon.holder = Some(key.clone());
                    weapon
                }),
            None => owned.weapon_of(&key).cloned().map(|mut weapon| {
                weapon.holder = None;
                weapon
            }),
        };
        if let Some(weapon) = change {
            let task = self.library.update(cx, |library, cx| {
                library.update_owned_weapon(account, weapon, cx)
            });
            report_characters(task, cx);
        }
    }

    /// Gives the weapon picker the account's copies of the open character's
    /// weapon type, the one it holds picked: the rarest first, then by name;
    /// a copy another character holds says who.
    pub(super) fn sync_held_weapon(&mut self, key: &str, cx: &mut Context<Self>) {
        let library = self.library.read(cx);
        let planner = library.planner();
        let Some(character) = planner.character(key) else {
            return;
        };
        let owned = library.owned(self.account(cx));
        let mut copies: Vec<_> = (owned.weapons.iter())
            .filter_map(|copy| Some((copy, planner.weapon(&copy.key)?)))
            .filter(|(_, weapon)| weapon.weapon == character.weapon)
            .collect();
        copies.sort_by(|(a, wa), (b, wb)| {
            (wb.rarity.cmp(&wa.rarity))
                .then_with(|| wa.name.cmp(&wb.name))
                .then_with(|| b.refinement.cmp(&a.refinement))
                .then_with(|| b.level.cmp(&a.level))
        });
        let items: Vec<PickerItem<Option<i64>>> =
            std::iter::once(PickerItem::new(t!("archive-no-weapon"), None))
                .chain(copies.into_iter().map(|(copy, weapon)| {
                    let label = t!(
                        "archive-held-weapon",
                        name = weapon.name.as_str(),
                        refinement = copy.refinement,
                        level = copy.level.level,
                        cap = copy.level.cap()
                    );
                    let label = match copy.holder.as_deref().filter(|holder| *holder != key) {
                        Some(holder) => t!(
                            "archive-weapon-held-by",
                            weapon = label,
                            holder = planner
                                .character(holder)
                                .map_or(holder, |c| c.name.as_str())
                        ),
                        None => label,
                    };
                    PickerItem::new(label, Some(copy.id))
                }))
                .collect();
        let held = owned.weapon_of(key).map(|copy| copy.id);
        self.held_weapon.update(cx, |picker, cx| {
            if picker.items() != items.as_slice() {
                picker.set_items(items, cx);
            }
            if picker.selected_value() != Some(&held) {
                picker.set_selected_value(&held, cx);
            }
        });
    }

    /// Asks before forgetting that the account owns `key`.
    pub(super) fn confirm_disown(
        &mut self,
        key: String,
        name: String,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(account) = self.account(cx) else {
            return;
        };
        let library = self.library.downgrade();
        confirm_destructive(
            window,
            cx,
            t!("archive-remove-character-title", name = name.as_str()),
            t!("archive-remove-character-help"),
            t!("archive-remove"),
            move |_, cx| {
                let key = key.clone();
                let task = library.update(cx, |library, cx| {
                    library.remove_owned_character(account, key, cx)
                });
                if let Ok(task) = task {
                    report_characters(task, cx);
                }
            },
        );
    }

    /// Sets the page's controls from what the account owns when the page
    /// opens or the owned level changes: the level picker; on opening, the
    /// ascension row the player stands at (the last for a character not
    /// owned) and the talent slider at their skill's level.
    pub(super) fn sync_controls(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let owned = self.owned_character(key, cx);
        let current = (key.to_owned(), owned.as_ref().map(|c| c.level));
        if self.synced.as_ref() == Some(&current) {
            return;
        }
        let first_time = self.synced.as_ref().is_none_or(|(open, _)| open != key);
        self.synced = Some(current);
        let bounds = super::model::ascension_bounds();
        if first_time {
            self.level_row = (owned.as_ref())
                .and_then(|owned| super::model::row_at(&bounds, owned.level))
                .unwrap_or(bounds.len() - 1);
        }
        let Some(owned) = owned else { return };
        let levels = Level::steps();
        let index = levels.iter().position(|l| *l == owned.level).unwrap_or(0);
        self.owned_level.update(cx, |select, cx| {
            select.set_selected_value(&index, cx);
        });
        if first_time {
            let skill = f32::from(owned.talents[1]);
            self.talent_level
                .update(cx, |slider, cx| slider.set_value(skill, window, cx));
        }
    }

    /// What the player has, in the banner: level, constellation, talents,
    /// weapon, favourite, and the way to remove the character.
    pub(super) fn my_character(
        &self,
        character: &OwnedCharacter,
        name: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let muted = cx.theme().colors.muted;
        let gold = wish_ui::theme::rarity(wish_core::model::Rarity::Five, cx);
        let favourite = {
            let key = character.key.clone();
            let (icon, label) = if character.favourite {
                (IconName::StarFill, t!("archive-remove-favourite"))
            } else {
                (IconName::Star, t!("archive-add-favourite"))
            };
            icon_button("favourite", icon, label)
                .quiet(cx)
                .when(character.favourite, |this| this.text_color(gold))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_favourite(&key, cx);
                }))
        };
        let remove = button("disown")
            .quiet(cx)
            .label(t!("archive-remove"))
            .on_click(cx.listener({
                let (key, name) = (character.key.clone(), name.to_owned());
                move |this, _, window, cx| {
                    this.confirm_disown(key.clone(), name.clone(), window, cx);
                }
            }));

        let constellation = {
            let owned = character.clone();
            (0..=MAX_CONSTELLATION)
                .fold(Segmented::new("constellation"), |seg, c| {
                    seg.option(format!("C{c}"))
                })
                .selected(usize::from(character.constellation))
                .on_select(cx.listener(move |this, ix: &usize, _, cx| {
                    let mut owned = owned.clone();
                    owned.constellation = *ix as u8;
                    this.save_owned(owned, cx);
                }))
        };
        let names = crate::features::planner::talent_names();
        let mut talents = Vec::with_capacity(names.len());
        for (ix, talent) in names.iter().enumerate() {
            let level = character.talents[ix];
            let step = |delta: i8, icon: IconName, label: String, cx: &mut Context<Self>| {
                let mut owned = character.clone();
                let to = level.saturating_add_signed(delta).clamp(1, MAX_TALENT);
                owned.talents[ix] = to;
                icon_button(format!("talent-{ix}-{delta}"), icon, label)
                    .quiet(cx)
                    .size_9()
                    .unavailable(to == level)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.save_owned(owned.clone(), cx);
                    }))
            };
            let (lower, raise) = (
                step(
                    -1,
                    IconName::Minus,
                    t!("archive-lower-talent", talent = talent.as_str()),
                    cx,
                ),
                step(
                    1,
                    IconName::Plus,
                    t!("archive-raise-talent", talent = talent.as_str()),
                    cx,
                ),
            );
            talents.push(
                div()
                    .v_flex()
                    .gap_1()
                    .child(div().text_sm().text_color(muted).child(talent.clone()))
                    .child(
                        div()
                            .h_flex()
                            .gap_1()
                            .child(lower)
                            .child(
                                div()
                                    .w(rems(2.))
                                    .text_center()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(level.to_string()),
                            )
                            .child(raise),
                    ),
            );
        }

        // The copy it holds, picked among the account's weapons of its type.
        let held_weapon = div().w(rems(20.)).child(
            picker("held-weapon", &self.held_weapon)
                .accessibility_label(t!("archive-fact-weapon"))
                .menu_width(rems(24.)),
        );
        // In the banner, under the facts, a rule above it (the user's ask on
        // 2026-12-27: one block instead of a banner and a card).
        let separator = cx.theme().colors.separator;
        div()
            .v_flex()
            .gap_3()
            .pt_4()
            .border_t_1()
            .border_color(separator)
            .child(
                div()
                    .h_flex()
                    // Its buttons beside the title, off the art on the right.
                    .gap_4()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("archive-my-character")),
                    )
                    .child(div().h_flex().gap_1().child(favourite).child(remove)),
            )
            .child(
                div()
                    .h_flex()
                    .flex_wrap()
                    .items_start()
                    .gap_x_6()
                    .gap_y_4()
                    .child(field(
                        &t!("archive-level"),
                        div().w(rems(9.)).child(
                            picker("owned-level", &self.owned_level)
                                .accessibility_label(t!("archive-level"))
                                .menu_width(rems(9.)),
                        ),
                        cx,
                    ))
                    .child(field(&t!("archive-constellation"), constellation, cx))
                    .children(talents)
                    .child(field(&t!("archive-fact-weapon"), held_weapon, cx)),
            )
            .into_any_element()
    }
}

/// A control with its label above.
fn field(label: &str, control: impl IntoElement, cx: &App) -> Div {
    div()
        .v_flex()
        .gap_1()
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().colors.muted)
                .child(label.to_owned()),
        )
        .child(control)
}

/// Shows a notice if a write of the collection fails.
pub(super) fn report_characters<T: 'static>(task: gpui::Task<anyhow::Result<T>>, cx: &mut App) {
    report(task, t!("archive-characters-not-saved"), cx);
}
