//! A character's page: its banner (the wish art, the facts and, when the
//! account owns it, what the player has), then three tabs: the stats at each
//! ascension, a row of which picks the level whose cost shows; the talents
//! with their values at the talent level on the slider (and what a level
//! costs); the constellations.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Context, Div, FontWeight, ImageSource, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, SharedString, Styled as _, Window, div, img, rems,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::archive::{ArchiveData, CharacterPage, Talent};
use wish_core::model::Rarity;
use wish_core::planner::{Character, Level, PlanTarget, PlannerData};
use wish_ui::IconName;
use wish_ui::ScrollExt as _;
use wish_ui::Slider;
use wish_ui::StyledExt as _;

use super::super::shared::{HeroHeight, facts_line, hero_banner, level_badge, materials, table};
use super::model;
use super::{CharacterTab, CharactersView};
use crate::app::images::Images;
use wish_ui::format;
use wish_ui::{PageFrame, Segmented, badge, button, card, card_title, rich_text, theme};

/// The page's width under which the cost goes above the ascension table
/// rather than beside it, in rems.
const STATS_SIDE_BY_SIDE_REMS: f32 = 56.;

impl CharactersView {
    pub(super) fn render_character(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.sync_controls(key, window, cx);
        self.sync_held_weapon(key, cx);
        let owned = self.owned_character(key, cx);
        let library = self.library.read(cx);
        let (planner, archive, images) = (
            library.planner().clone(),
            library.archive().clone(),
            library.images(cx).clone(),
        );
        let back = button("back-to-characters")
            .quiet(cx)
            .icon(IconName::ArrowLeft)
            .label(t!("archive-all-characters"))
            .on_click(cx.listener(|this, _, _, cx| this.show_list(cx)));
        let (Some(character), Some(page)) = (planner.character(key), archive.character(key)) else {
            return PageFrame::new(
                t!("archive-character"),
                div().px_6().child(t!("archive-character-missing")),
            )
            .action(back)
            .into_any_element();
        };

        let width = crate::shell::content_width(window, cx);
        let mine = owned
            .as_ref()
            .map(|owned| self.my_character(owned, &character.name, cx));
        // Where the character stands, and where its plan takes it.
        let goal = (self.library.read(cx).plan(self.account(cx)).iter()).find_map(|entry| {
            match &entry.target {
                PlanTarget::Character { key, goal } if *key == character.key => Some(goal.to),
                _ => None,
            }
        });
        let tab = self.tab;
        let tabs = CharacterTab::ALL
            .iter()
            .fold(Segmented::new("character-tab"), |tabs, tab| {
                tabs.option(tab.label())
            })
            .selected(
                (CharacterTab::ALL.iter())
                    .position(|shown| *shown == tab)
                    .unwrap_or(0),
            )
            .on_select(cx.listener(|this, ix: &usize, _, cx| {
                if let Some(tab) = CharacterTab::ALL.get(*ix) {
                    this.tab = *tab;
                    cx.notify();
                }
            }));
        let content = match tab {
            CharacterTab::Stats => self.stats(
                character,
                page,
                (&planner, &archive, &images),
                (owned.as_ref().map(|owned| owned.level), goal),
                width > window.rem_size() * STATS_SIDE_BY_SIDE_REMS,
                cx,
            ),
            CharacterTab::Talents => self.talents(character, page, &planner, &images, cx),
            CharacterTab::Constellations => constellations(page, &images, cx),
        };

        let body = div()
            .id("character-page")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                div()
                    .v_flex()
                    .gap_6()
                    .px_6()
                    .pt_2()
                    .pb_8()
                    .child(hero(
                        character,
                        page,
                        mine,
                        &images,
                        (width, &self.hero),
                        window,
                        cx,
                    ))
                    .child(div().h_flex().child(tabs))
                    .child(content),
            );
        // Planned already: the way to the planner instead.
        let planned = (self.library.read(cx).plan(self.account(cx)).iter()).any(|entry| {
            matches!(&entry.target, PlanTarget::Character { key: planned, .. } if *planned == character.key)
        });
        let plan = if planned {
            let open = self.open_planner.clone();
            button("plan-character")
                .icon(IconName::Calculator)
                .label(t!("archive-in-planner"))
                .on_click(move |_, window, cx| open(window, cx))
        } else {
            button("plan-character")
                .primary()
                .icon(IconName::Plus)
                .label(t!("archive-add-to-planner"))
                .on_click(cx.listener({
                    let (key, name) = (character.key.clone(), character.name.clone());
                    move |this, _, _, cx| this.add_to_plan(key.clone(), name.to_string(), cx)
                }))
        };
        let mut frame = PageFrame::new(character.name.to_string(), body).action(plan);
        if owned.is_none() {
            frame = frame.action(
                button("own-character")
                    .icon(IconName::Plus)
                    .label(t!("archive-add-character"))
                    .on_click(cx.listener({
                        let (key, name) = (character.key.clone(), character.name.clone());
                        move |this, _, _, cx| this.own(key.clone(), name.to_string(), cx)
                    })),
            );
        }
        let mut frame = frame.action(back);
        if let Some(title) = &page.title {
            frame = frame.subtitle(title.to_string());
        }
        frame.body_scrolls().into_any_element()
    }

    /// The Stats tab: the ascension table, a row of which picks the level,
    /// and what reaching that level costs, beside it (`side_by_side`) or
    /// above it. `marks` is where the owned character stands and where its
    /// plan takes it.
    fn stats(
        &self,
        character: &Character,
        page: &CharacterPage,
        (planner, archive, images): (&PlannerData, &ArchiveData, &Images),
        (now, goal): (Option<Level>, Option<Level>),
        side_by_side: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = model::ascension(archive, page);
        let bounds: Vec<Level> = rows.iter().map(|(level, _)| *level).collect();
        let picked = self.level_row.min(bounds.len().saturating_sub(1));
        let marks = (
            now.and_then(|level| model::row_at(&bounds, level)),
            goal.and_then(|level| model::row_at(&bounds, level)),
        );
        let table = ascension_table(page, rows, picked, marks, cx);
        let Some(level) = bounds.get(picked) else {
            return table;
        };
        let cost = model::stats(planner, character, *level);
        let muted = cx.theme().colors.muted;
        let cost_card = card(cx)
            .p_4()
            .gap_3()
            .child(
                card_title(
                    t!("archive-to-reach", level = cost.level_label.as_str()),
                    cx,
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("archive-from-level-one")),
                ),
            )
            .child(materials(&cost.cost, planner, images, cx));
        if side_by_side {
            div()
                .h_flex()
                .items_start()
                .gap_4()
                .child(div().flex_1().min_w_0().child(table))
                .child(cost_card.w(rems(24.)).flex_none())
                .into_any_element()
        } else {
            div()
                .v_flex()
                .gap_4()
                .child(cost_card)
                .child(table)
                .into_any_element()
        }
    }

    fn talents(
        &self,
        character: &Character,
        page: &CharacterPage,
        planner: &PlannerData,
        images: &Images,
        cx: &Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let talent = model::talent_cost(planner, character, self.talent_level(cx));
        let level = talent.level;
        let level_card = card(cx)
            .p_4()
            .gap_3()
            .child(
                card_title(t!("archive-talent-level"), cx)
                    .child(level_badge(&t!("archive-talent-badge", level = level), cx)),
            )
            .child(
                Slider::new(&self.talent_level)
                    .cursor_pointer()
                    .accessibility_label(t!("archive-talent-level")),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.muted)
                    .child(talent.note.clone()),
            )
            .when_some(talent.cost.as_ref(), |this, cost| {
                this.child(materials(cost, planner, images, cx))
            });

        div()
            .v_flex()
            .gap_4()
            .child(level_card)
            .children(
                page.talents
                    .iter()
                    .map(|talent| talent_card(talent, level, images, cx)),
            )
            .into_any_element()
    }
}

/// The stats at each bound of each ascension phase, as the game writes the
/// level: "20/20" before ascending, "20/40" after. Each row is a button that
/// picks its level (`picked` is tinted); the row the owned character stands
/// at and the one its plan goes to are marked (`marks`).
fn ascension_table(
    page: &CharacterPage,
    rows: Vec<(Level, [String; 5])>,
    picked: usize,
    (now, goal): (Option<usize>, Option<usize>),
    cx: &mut Context<CharactersView>,
) -> AnyElement {
    let (muted, separator, foreground, accent) = {
        let colors = &cx.theme().colors;
        (
            colors.muted,
            colors.separator,
            colors.foreground,
            colors.accent.color,
        )
    };
    let radius = cx.theme().layout.field_radius;
    // The level (with what marks its row) in a column of its own, the
    // numbers right-aligned in the others.
    let cells = |cells: [String; 5], mark: Option<String>, cx: &App| {
        div()
            .w_full()
            .h_flex()
            .gap_4()
            .children(cells.into_iter().enumerate().map(|(ix, cell)| {
                if ix == 0 {
                    div()
                        .w(rems(11.))
                        .h_flex()
                        .gap_2()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(cell)
                        .children(
                            mark.clone()
                                .map(|mark| badge(mark, wish_ui::theme::soft(accent), cx)),
                        )
                } else {
                    div().flex_1().text_right().child(cell)
                }
            }))
    };
    let header = div()
        // The rows' padding: the buttons' 16 px.
        .px_4()
        .pb_2()
        .mb_1()
        .text_sm()
        .text_color(muted)
        .border_b_1()
        .border_color(separator)
        .child(cells(
            [
                t!("archive-level"),
                format::stat("Base HP"),
                format::stat("Base ATK"),
                format::stat("Base DEF"),
                format::stat(&page.stats.special),
            ],
            None,
            cx,
        ));
    let rows: Vec<_> = (rows.into_iter().enumerate())
        .map(|(ix, (level, values))| {
            // Where it is, else where its plan takes it.
            let mark = if Some(ix) == now {
                Some(t!("archive-level-now"))
            } else if Some(ix) == goal {
                Some(t!("archive-level-goal"))
            } else {
                None
            };
            let row = button(SharedString::from(format!("ascension-{ix}")))
                .full_width()
                // Its height given: a press keeps the whole row (`gpui.md`).
                .h(rems(2.5))
                .rounded(radius)
                .accessibility_label(t!(
                    "archive-level-cap",
                    level = level.level,
                    cap = level.cap()
                ));
            let row = if ix == picked {
                row.colors(accent.opacity(0.14), foreground, accent.opacity(0.2))
            } else {
                row.quiet(cx)
            };
            row.child(cells(values, mark, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.level_row = ix;
                    cx.notify();
                }))
        })
        .collect();
    card(cx)
        .p_2()
        .pt_3()
        .child(header)
        .children(rows)
        .into_any_element()
}

/// The page's head: the wish art large on the right, over a blurred copy of
/// itself; on the left the element, the stars, the description, the facts
/// on a line and, when the account owns the character, what the player has
/// (`mine`).
fn hero(
    character: &Character,
    page: &CharacterPage,
    mine: Option<AnyElement>,
    images: &Images,
    (width, drawn): (Pixels, &HeroHeight),
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let rarity = if character.rarity == 5 {
        Rarity::Five
    } else {
        Rarity::Four
    };
    // The element, the weapon, the region and the affiliation say what they
    // are; the others say it first.
    let facts = facts_line(
        &[
            (None, Some(format::element(&character.element))),
            (None, Some(format::weapon_type(&character.weapon))),
            (None, page.region.as_deref().map(str::to_owned)),
            (None, page.affiliation.as_deref().map(str::to_owned)),
            (
                Some(t!("archive-fact-birthday")),
                page.birthday.as_deref().map(str::to_owned),
            ),
            (
                Some(t!("archive-fact-constellation")),
                page.constellation.as_deref().map(str::to_owned),
            ),
            (Some(t!("archive-released-in")), page.version.clone()),
        ],
        cx,
    );
    let info = div()
        .child(
            div()
                .h_flex()
                .gap_3()
                .children(
                    images
                        .element(&character.element)
                        .map(|icon| img(icon).size_9().flex_shrink_0()),
                )
                .child(
                    div()
                        .text_2xl()
                        .text_color(theme::rarity(rarity, cx))
                        .child("★".repeat(usize::from(character.rarity))),
                ),
        )
        .children(
            page.description
                .as_deref()
                .map(|text| div().text_lg().line_clamp(3).child(rich_text(text))),
        )
        .child(facts);
    // Wider with what the player has in it, which needs the room.
    let text = if mine.is_some() { 0.65 } else { 0.55 };
    let info = info.children(mine);
    // The art is twice as wide as tall, its character in the middle third:
    // drawn larger than the banner, which crops it.
    hero_banner(
        info,
        images
            .splash(page.splash.as_deref())
            .map(|art| (art, 2., 1.3)),
        images.backdrop(page.splash.as_deref()),
        (width, text, drawn),
        window,
        cx,
    )
}

/// The dark round tile the game draws its white talent and constellation
/// glyphs on.
fn glyph(icon: Option<ImageSource>, cx: &App) -> Div {
    let theme = cx.theme();
    let tile = if theme.is_dark() {
        theme.colors.surface.background
    } else {
        theme.colors.foreground
    };
    div()
        .size_12()
        .flex_shrink_0()
        .rounded_full()
        .bg(tile)
        .p_1()
        .children(icon.map(|icon| img(icon).size_full()))
}

fn talent_card(talent: &Talent, level: u8, images: &Images, cx: &App) -> Div {
    let theme = cx.theme();
    let icon = talent.icon.as_deref().and_then(|file| images.skill(file));
    let values = talent.has_levels().then(|| table(talent.values(level), cx));
    card(cx).p_4().child(
        div()
            .h_flex()
            .items_start()
            .gap_4()
            .child(glyph(icon, cx))
            .child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(
                        div()
                            .v_flex()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(theme.colors.muted)
                                    .child(talent_kind(&talent.kind)),
                            )
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(talent.name.to_string()),
                            ),
                    )
                    .child(div().text_sm().child(rich_text(&talent.description)))
                    .children(values.map(|values| div().pt_1().child(values))),
            ),
    )
}

fn constellations(page: &CharacterPage, images: &Images, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .v_flex()
        .gap_4()
        .children(
            page.constellations
                .iter()
                .enumerate()
                .map(|(i, constellation)| {
                    let icon = constellation
                        .icon
                        .as_deref()
                        .and_then(|file| images.skill(file));
                    card(cx).p_4().child(
                        div()
                            .h_flex()
                            .items_start()
                            .gap_4()
                            .child(glyph(icon, cx))
                            .child(
                                div()
                                    .v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_2()
                                    .child(
                                        div()
                                            .h_flex()
                                            .gap_2()
                                            .child(badge(
                                                format!("C{}", i + 1),
                                                (
                                                    theme.colors.accent.color,
                                                    theme.colors.accent.color.opacity(0.16),
                                                ),
                                                cx,
                                            ))
                                            .child(
                                                div()
                                                    .text_lg()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .child(constellation.name.to_string()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .child(rich_text(&constellation.description)),
                                    ),
                            ),
                    )
                }),
        )
        .into_any_element()
}

impl CharactersView {
    /// Adds the character to the ascension planner, from where the player
    /// has it (or level 1) to 90 with talents to 10, and says so.
    fn add_to_plan(&mut self, key: String, name: String, cx: &mut Context<Self>) {
        let account = self.session.read(cx).account();
        let goal = self.library.read(cx).owned(account).character_goal(&key);
        let target = wish_core::planner::PlanTarget::Character { key, goal };
        let task = self.library.update(cx, |library, cx| {
            library.add_plan_entry(account, target, cx)
        });
        let from = goal.from;
        crate::app::notices::report_outcome(
            task,
            t!("archive-not-planned", name = name.as_str()),
            move |_| {
                t!(
                    "archive-character-planned",
                    name = name.as_str(),
                    level = from.level
                )
            },
            cx,
        );
    }
}

/// A talent's kind, from the data's English: "Normal Attack", "Passive"…
fn talent_kind(english: &str) -> String {
    match english {
        "Normal Attack" => t!("archive-kind-normal-attack"),
        "Elemental Skill" => t!("archive-kind-elemental-skill"),
        "Elemental Burst" => t!("archive-kind-elemental-burst"),
        "Alternate Sprint" => t!("archive-kind-alternate-sprint"),
        "Passive" => t!("archive-kind-passive"),
        other => other.to_owned(),
    }
}
