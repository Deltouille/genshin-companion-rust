//! A list of materials: the known ones on their rarity tiles, in the game's
//! inventory order, then those the game data doesn't have, by name. Each
//! opens the inventory dialog. "Still needed" shows its list by kind, each
//! under its title; "Missing only" leaves out what the bag already covers.

use std::collections::BTreeMap;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div,
};
use herogpui::theme::ActiveTheme as _;
use wish_core::planner::{CustomItem, MaterialKind};
use wish_ui::StyledExt as _;
use wish_ui::{MaterialTile, badge, format};

use super::super::model::{KnownMaterial, MaterialsModel, NamedMaterial};
use super::{Actions, Look};

/// `materials` as tiles and badges, or "Nothing to spend.". `scope` keeps the
/// tiles' ids apart from other lists'.
pub(super) fn grid(
    scope: &str,
    materials: &MaterialsModel,
    look: &Look,
    actions: &Actions,
    cx: &App,
) -> AnyElement {
    if let Some(empty) = empty(materials, look, cx) {
        return empty;
    }
    let tiles: Vec<AnyElement> = shown_known(materials, look)
        .filter_map(|line| tile(scope, line, look, actions, cx))
        .collect();
    let named = named_badges(scope, materials, look, actions, cx);
    div()
        .v_flex()
        .gap_2()
        .child(div().h_flex().flex_wrap().gap_2().children(tiles))
        .when(!named.is_empty(), |this| {
            this.child(div().h_flex().flex_wrap().gap_2().children(named))
        })
        .into_any_element()
}

/// The same by kind, each under its title, the kinds side by side as room
/// allows: "Still needed".
pub(super) fn grouped(
    scope: &str,
    materials: &MaterialsModel,
    look: &Look,
    actions: &Actions,
    cx: &App,
) -> AnyElement {
    if let Some(empty) = empty(materials, look, cx) {
        return empty;
    }
    let muted = cx.theme().colors.muted;
    let mut kinds: BTreeMap<MaterialKind, Vec<&KnownMaterial>> = BTreeMap::new();
    for line in shown_known(materials, look) {
        kinds.entry(line.kind).or_default().push(line);
    }
    let group = |title: String, tiles: Vec<AnyElement>| {
        div()
            .v_flex()
            .gap_1p5()
            .child(div().text_xs().text_color(muted).child(title))
            .child(div().h_flex().flex_wrap().gap_2().children(tiles))
    };
    let groups = kinds.into_iter().map(|(kind, lines)| {
        let tiles = (lines.into_iter())
            .filter_map(|line| tile(scope, line, look, actions, cx))
            .collect();
        group(format::material_kind(kind), tiles)
    });
    // The materials the game data doesn't have, in a group of their own.
    let named = named_badges(scope, materials, look, actions, cx);
    let named = (!named.is_empty()).then(|| group(t!("planner-named-materials"), named));
    div()
        .h_flex()
        .flex_wrap()
        .items_start()
        .gap_x_6()
        .gap_y_4()
        .children(groups)
        .children(named)
        .into_any_element()
}

/// "Nothing to spend.", or, with "Missing only" on and nothing missing,
/// "Everything is covered.".
fn empty(materials: &MaterialsModel, look: &Look, cx: &App) -> Option<AnyElement> {
    let text = if materials.is_empty() {
        t!("planner-nothing-to-spend")
    } else if look.missing_only
        && materials.known.iter().all(|line| line.lack == 0)
        && materials.named.iter().all(|line| line.lack == 0)
    {
        t!("planner-all-covered")
    } else {
        return None;
    };
    Some(
        div()
            .text_sm()
            .text_color(cx.theme().colors.muted)
            .child(text)
            .into_any_element(),
    )
}

/// The known materials shown: all, or with "Missing only" those still
/// lacking.
fn shown_known<'a>(
    materials: &'a MaterialsModel,
    look: &Look,
) -> impl Iterator<Item = &'a KnownMaterial> {
    let missing_only = look.missing_only;
    (materials.known.iter()).filter(move |line| !missing_only || line.lack > 0)
}

/// One known material on its tile: what is still lacking under it, greyed
/// out when nothing is, its crafted count, and a dot when its domain is open
/// today.
fn tile(
    scope: &str,
    line: &KnownMaterial,
    look: &Look,
    actions: &Actions,
    cx: &App,
) -> Option<AnyElement> {
    let material = look.planner.material(line.id)?;
    let item = CustomItem::Material(line.id);
    Some(
        clickable(format!("{scope}-{}", line.id), item, &line.tip, actions, cx)
            .child(
                MaterialTile::new(
                    look.images.material(material),
                    material.rarity,
                    format::compact(line.lack),
                )
                .done(line.lack == 0)
                .crafted(line.crafted)
                .open_today(line.open_today && line.lack > 0),
            )
            .into_any_element(),
    )
}

/// The materials only known by name, as badges.
fn named_badges(
    scope: &str,
    materials: &MaterialsModel,
    look: &Look,
    actions: &Actions,
    cx: &App,
) -> Vec<AnyElement> {
    let theme = cx.theme();
    let missing_only = look.missing_only;
    (materials.named.iter())
        .filter(|line| !missing_only || line.lack > 0)
        .map(|line: &NamedMaterial| {
            let item = CustomItem::Named(line.name.clone());
            let id = format!("{scope}-named-{}", line.name);
            clickable(id, item, &line.tip, actions, cx)
                .child(
                    badge(
                        line.label(),
                        (theme.colors.foreground, theme.colors.default.color),
                        cx,
                    )
                    .text_sm()
                    .when(line.lack == 0, |this| this.opacity(0.35)),
                )
                .into_any_element()
        })
        .collect()
}

/// A material that opens the inventory dialog when clicked.
fn clickable(
    id: String,
    item: CustomItem,
    tip: &str,
    actions: &Actions,
    cx: &App,
) -> gpui::Stateful<Div> {
    let tip = SharedString::from(tip.to_owned());
    let open = actions.open_material.clone();
    div()
        .id(SharedString::from(id))
        .rounded(cx.theme().layout.field_radius)
        .cursor_pointer()
        .hover(|style| style.opacity(0.8))
        .on_click(move |_, window, cx| open(item.clone(), window, cx))
        .tooltip(move |window, cx| wish_ui::Tooltip::new(tip.clone()).build(window, cx))
}
