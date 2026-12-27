//! An entry's card: its picture, name and detail (the handle that moves the
//! card), its pause, edit and remove buttons, the sliders of its goal one
//! above the other with quick goals beside them, its materials and its
//! resin. A custom entry of earlier versions has no sliders. Folded (the
//! page's compact view), its goal on a line and its resin; paused, a line
//! that says so instead of its materials.

use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, AppContext as _, CursorStyle, Div, Entity, FontWeight, ImageSource,
    InteractiveElement as _, IntoElement, ObjectFit, ParentElement as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, Styled as _, StyledImage as _, Window, div, img,
};
use herogpui::theme::ActiveTheme as _;
use wish_ui::Icon;
use wish_ui::IconName;
use wish_ui::StyledExt as _;
use wish_ui::{PickerState, button, card, icon_button, menu_button, theme};
use wish_ui::{Slider, SliderState};

use super::super::controls::Move;
use super::super::model::{EntryModel, PlannerModel, Portrait, Ranges, talent_names};
use super::super::resin;
use super::drag::{CardPreview, DraggedEntry, droppable};
use super::materials::grid;
use super::{Actions, Look, Preset};

/// The sliders of an entry: its level, and a character's three talents.
#[derive(Clone)]
pub(in super::super) struct CardControls {
    pub level: Entity<SliderState>,
    pub talents: Vec<Entity<SliderState>>,
}

/// Entry `index` of the model's, as a card.
#[derive(IntoElement)]
pub(in super::super) struct EntryCard {
    pub model: Rc<PlannerModel>,
    pub index: usize,
    /// None until the view has made them (a moment after the entry appears).
    pub controls: Option<CardControls>,
    /// Its move menu; none while it is the plan's only entry, or until the
    /// view has made it.
    pub moves: Option<Entity<PickerState<Move>>>,
    /// This card is the one being moved.
    pub dragged: bool,
    pub look: Look,
    pub actions: Actions,
}

impl RenderOnce for EntryCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let entry = &self.model.entries[self.index];
        let id = entry.id();
        let scope = format!("entry-{id}");
        let resin_line =
            || resin::entry_resin(id, &entry.resin, &self.look.resin, &self.look.images, cx);
        // Paused: a line that says so, in place of its materials and resin.
        let tiles = if entry.paused {
            paused_note(cx).into_any_element()
        } else if self.look.compact {
            div().v_flex().children(resin_line()).into_any_element()
        } else {
            div()
                .v_flex()
                .gap_3()
                .child(grid(
                    &scope,
                    &entry.materials,
                    &self.look,
                    &self.actions,
                    cx,
                ))
                .children(resin_line())
                .into_any_element()
        };
        let edit = entry.editable().then(|| {
            let edit = self.actions.edit.clone();
            icon_button(
                SharedString::from(format!("edit-plan-{id}")),
                IconName::Settings,
                t!("planner-edit", name = entry.name.as_str()),
            )
            .quiet(cx)
            .on_click(move |_, window, cx| edit(id, window, cx))
            .into_any_element()
        });
        let header = entry_header(entry, edit, self.moves, &self.look, &self.actions, cx);
        let theme = cx.theme();
        let card = match (&entry.ranges, &self.controls) {
            // The free-form entries of earlier versions: no sliders.
            (None, _) => card(cx).p_4().gap_4().child(header).child(tiles),
            // Folded: the goal on a line.
            (Some(goal), _) if self.look.compact => card(cx)
                .p_4()
                .gap_3()
                .child(header)
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(goal_line(goal)),
                )
                .child(tiles),
            (Some(_), None) => return card(cx).p_4().child(header).into_any_element(),
            (Some(goal), Some(controls)) => {
                let preset = |preset: Preset, label: String| {
                    let apply = self.actions.preset.clone();
                    let key = match preset {
                        Preset::Level(level) => format!("{}-{}", level.level, level.phase),
                        Preset::Talents(level) => format!("t{level}"),
                    };
                    button(SharedString::from(format!("preset-{id}-{key}")))
                        .label(label)
                        .small()
                        .quiet(cx)
                        .on_click(move |_, window, cx| apply(id, preset, window, cx))
                };
                // Quick goals for the level, among those it goes through.
                let level_presets: Vec<_> = (goal.steps.iter())
                    .filter(|level| matches!(level.level, 80 | 90) && level.cap() == 90)
                    .map(|level| {
                        preset(
                            Preset::Level(*level),
                            format!("{}/{}", level.level, level.cap()),
                        )
                    })
                    .collect();
                let level_row = slider_row(
                    &t!("planner-level"),
                    goal.level_text(),
                    Slider::new(&controls.level)
                        .cursor_pointer()
                        .accessibility_label(t!("planner-level-of", name = entry.name.as_str())),
                    cx,
                )
                .child(div().h_flex().gap_1().children(level_presets));
                // The three talents at once.
                let talent_presets = (!goal.talents.is_empty()).then(|| {
                    div()
                        .h_flex()
                        .gap_1()
                        .text_sm()
                        .child(
                            div()
                                .flex_1()
                                .text_color(theme.colors.muted)
                                .child(t!("planner-talents-to")),
                        )
                        .children([8, 9, 10].map(|to| preset(Preset::Talents(to), to.to_string())))
                });
                let talent_rows = talent_names()
                    .into_iter()
                    .zip(&controls.talents)
                    .zip(&goal.talents)
                    .map(|((label, state), &(from, to))| {
                        slider_row(
                            &label,
                            format!("{from} → {to}"),
                            Slider::new(state).cursor_pointer().accessibility_label(t!(
                                "planner-talent-of",
                                name = entry.name.as_str(),
                                talent = label.as_str()
                            )),
                            cx,
                        )
                    });
                card(cx)
                    .p_4()
                    .gap_4()
                    .child(header)
                    .when_some(entry.warning.clone(), |this, warning| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(theme.colors.warning.color)
                                .child(warning),
                        )
                    })
                    .child(
                        div()
                            .v_flex()
                            .gap_3()
                            .child(level_row)
                            .children(talent_rows)
                            .children(talent_presets),
                    )
                    .child(tiles)
            }
        };
        droppable(card, id, self.dragged, &self.actions, cx).into_any_element()
    }
}

/// An entry's picture, name and detail, with its edit and remove buttons. Its
/// grip opens the move menu, the keyboard's way to reorder the plan; the
/// picture and the name are the handle that drags the card.
fn entry_header(
    entry: &EntryModel,
    edit: Option<AnyElement>,
    moves: Option<Entity<PickerState<Move>>>,
    look: &Look,
    actions: &Actions,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let id = entry.id();
    let preview = CardPreview::of(entry, look);
    let (name, detail) = (preview.name().clone(), preview.detail().cloned());
    let picture = preview.picture().render(cx);
    let dragged = DraggedEntry { id, card: preview };
    let start_drag = actions.start_drag.clone();
    let grip = Icon::new(IconName::GripVertical)
        .size_4()
        .flex_shrink_0()
        .text_color(theme.colors.muted);
    // With somewhere to go, the grip is the move menu's button.
    let grip = match moves.filter(|menu| !menu.read(cx).is_empty()) {
        Some(menu) => menu_button(
            SharedString::from(format!("plan-moves-{id}")),
            &menu,
            grip,
            t!("planner-move-menu", name = name.as_ref()),
        )
        .into_any_element(),
        None => grip.into_any_element(),
    };
    // The picture and the name are the handle that drags the card.
    let handle = div()
        .id(SharedString::from(format!("plan-handle-{id}")))
        .h_flex()
        .flex_1()
        .min_w_0()
        .gap_2()
        .cursor(CursorStyle::OpenHand)
        .on_drag(dragged, move |dragged, _, _, cx| {
            start_drag(dragged.id, cx);
            cx.new(|_| dragged.clone())
        })
        .tooltip(|window, cx| wish_ui::Tooltip::new(t!("planner-drag")).build(window, cx))
        .child(picture)
        .child(
            div()
                .v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .child(name.clone()),
                )
                .children(detail.map(|detail| {
                    div()
                        .text_sm()
                        .truncate()
                        .text_color(theme.colors.muted)
                        .child(detail)
                })),
        );
    // Paused, it is left out of every count until resumed.
    let pause = {
        let (toggle, paused) = (actions.pause.clone(), entry.paused);
        let (icon, tip) = if paused {
            (
                IconName::Play,
                t!("planner-resume-tooltip", name = name.as_ref()),
            )
        } else {
            (
                IconName::Pause,
                t!("planner-pause-tooltip", name = name.as_ref()),
            )
        };
        icon_button(SharedString::from(format!("pause-plan-{id}")), icon, tip)
            .quiet(cx)
            .on_click(move |_, window, cx| toggle(id, !paused, window, cx))
    };
    let remove = actions.remove.clone();
    let remove_name = name.to_string();
    div()
        .h_flex()
        .gap_1()
        .child(grip)
        .child(handle)
        .child(pause)
        .children(edit)
        .child(
            icon_button(
                SharedString::from(format!("remove-plan-{id}")),
                IconName::Close,
                t!("planner-remove-tooltip", name = name.as_ref()),
            )
            .quiet(cx)
            .on_click(move |_, window, cx| remove(id, remove_name.clone(), window, cx)),
        )
}

/// What a paused card shows in place of its materials.
fn paused_note(cx: &App) -> Div {
    let muted = cx.theme().colors.muted;
    div()
        .h_flex()
        .gap_2()
        .text_sm()
        .text_color(muted)
        .child(Icon::new(IconName::Pause).small().text_color(muted))
        .child(div().flex_1().min_w_0().child(t!("planner-paused-note")))
}

/// A folded card's goal: "70/70 → 90/90 · 6 → 9 · 8 → 10 · 8 → 10".
fn goal_line(goal: &Ranges) -> String {
    std::iter::once(goal.level_text())
        .chain(
            goal.talents
                .iter()
                .map(|(from, to)| format!("{from} → {to}")),
        )
        .collect::<Vec<_>>()
        .join(" · ")
}

/// A slider with its label and the range it shows.
fn slider_row(label: &str, value: String, slider: Slider, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .v_flex()
        .gap_1p5()
        .child(
            div()
                .h_flex()
                .justify_between()
                .text_sm()
                .child(div().text_color(theme.colors.muted).child(label.to_owned()))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(value)),
        )
        .child(slider)
}

/// What a card shows in the corner, ready to draw: a character's or
/// weapon's icon on its rarity tile, or a sign for a custom entry.
#[derive(Clone)]
pub(super) enum Picture {
    Icon(Option<ImageSource>, u8),
    Custom(u8),
    CustomWeapon(u8),
    Entry,
}

impl Picture {
    pub(super) fn of(portrait: &Portrait, look: &Look) -> Self {
        match portrait {
            Portrait::Character(key, stars) => Picture::Icon(
                (look.planner.character(key)).and_then(|c| look.images.character(c)),
                *stars,
            ),
            Portrait::Weapon(key, stars) => Picture::Icon(
                (look.planner.weapon(key)).and_then(|w| look.images.weapon(w)),
                *stars,
            ),
            Portrait::Custom(stars) => Picture::Custom(*stars),
            Portrait::CustomWeapon(stars) => Picture::CustomWeapon(*stars),
            Portrait::Entry => Picture::Entry,
        }
    }

    pub(super) fn render(&self, cx: &App) -> Div {
        let theme = cx.theme();
        let tile = div()
            .size_12()
            .flex_shrink_0()
            .rounded(theme.layout.field_radius);
        match self {
            Picture::Icon(icon, stars) => tile
                .overflow_hidden()
                .bg(theme::stars_tile(*stars, cx))
                .children(
                    icon.clone()
                        .map(|icon| img(icon).size_full().object_fit(ObjectFit::Contain)),
                ),
            Picture::Custom(stars) => tile
                .bg(theme::stars_tile(*stars, cx))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(IconName::Sparkles)
                        .size_6()
                        .text_color(gpui::white().opacity(0.9)),
                ),
            Picture::CustomWeapon(stars) => tile
                .bg(theme::stars_tile(*stars, cx))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(IconName::Swords)
                        .size_6()
                        .text_color(gpui::white().opacity(0.9)),
                ),
            Picture::Entry => tile
                .bg(theme.colors.default.color)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(IconName::Sparkles)
                        .size_6()
                        .text_color(theme.colors.muted),
                ),
        }
    }
}
