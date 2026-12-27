//! The app's look, after HeroUI v3's default theme, on HeroGPUI's tokens: a
//! light grey page (a near-black one in the dark theme), white surfaces edged
//! by a hairline ring and a soft drop instead of a border ([`surface_shadow`]),
//! one blue accent for what is current or primary, and the Inter typeface;
//! the colour is kept for the game's data (rarities, elements, charts).
//! Corners: pills for buttons and chips, [`radius`] for fields and list rows,
//! [`surface_radius`] for cards, menus and dialogs, [`inner_radius`] for what
//! sits inside them.
//!
//! Every raw colour lives in `theme.json`: its `heroui` sections set
//! HeroGPUI's tokens (read with `cx.theme().colors`), its `app` sections the
//! roles HeroUI has no token for (read here as a [`Palette`]). The two
//! themes are registered as HeroGPUI's `light` and `dark`, so following the
//! system's appearance switches between them.
//!
//! Rarity colours follow the game's convention (5★ gold, 4★ purple); they are
//! always paired with the written rarity ("5★"), never the only cue.

use std::borrow::Cow;
use std::sync::LazyLock;

use gpui::{
    App, Background, BoxShadow, Hsla, Pixels, Rgba, Window, linear_color_stop, linear_gradient, px,
};
use herogpui::core::Color;
use herogpui::theme::{
    ActiveTheme as _, ComponentTheme, ComponentThemes, TableStyle, Theme, ThemeProvider, use_theme,
};
use serde_json::Value;
use wish_core::model::Rarity;

const THEMES: &str = include_str!("theme.json");

/// Inter 4.1 (SIL Open Font License, `fonts/Inter-OFL.txt`), in the weights
/// the pages use: the static fonts of its `Inter.ttc` collection, one file
/// each, since GPUI can't vary a variable font's weight.
const FONTS: [&[u8]; 5] = [
    include_bytes!("../fonts/Inter-Regular.ttf"),
    include_bytes!("../fonts/Inter-Medium.ttf"),
    include_bytes!("../fonts/Inter-SemiBold.ttf"),
    include_bytes!("../fonts/Inter-Bold.ttf"),
    include_bytes!("../fonts/Inter-Black.ttf"),
];

/// A table recipe whose cells have no padding of their own, so what they
/// draw (a row's tint) reaches their edges (the cells pad their content),
/// and whose header has no fill: HeroGPUI rounds it at both ends, and the
/// page draws it under the names itself, round at the top only.
pub const FLUSH_TABLE: &str = "flush";

/// The typeface of the whole window.
pub const FONT: &str = "Inter";

/// The typeface of what is read character by character (a path, a licence).
pub const MONO_FONT: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "DejaVu Sans Mono"
};

/// Registers the app's typeface and its two themes, the light one active
/// (the window switches to the system's appearance when it opens:
/// [`follow_system`]).
pub fn install(cx: &mut App) {
    cx.text_system()
        .add_fonts(FONTS.iter().map(|font| Cow::Borrowed(*font)).collect())
        .expect("the bundled fonts load");
    let (light, dark) = THEME_PAIR.clone();
    ThemeProvider::init_with(light, cx);
    cx.global_mut::<ThemeProvider>().insert(dark);
}

/// Follows the system's light or dark appearance while `window` is open.
pub fn follow_system(window: &mut Window, cx: &mut App) {
    herogpui::theme::follow_system_appearance(window, cx);
}

/// Shows the dark theme, or the light one (the gallery and the screenshot
/// tool shoot both).
pub fn set_dark(dark: bool, cx: &mut App) {
    herogpui::theme::stop_following_system_appearance(cx);
    use_theme(if dark { "dark" } else { "light" }, cx).expect("both themes are registered");
}

/// The light and dark themes, built once from `theme.json`.
static THEME_PAIR: LazyLock<(Theme, Theme)> = LazyLock::new(|| {
    (
        build_theme("light", Theme::light(), &PALETTES.0),
        build_theme("dark", Theme::dark(), &PALETTES.1),
    )
});

fn file() -> &'static Value {
    static FILE: LazyLock<Value> =
        LazyLock::new(|| serde_json::from_str(THEMES).expect("theme.json parses"));
    &FILE
}

/// `value` as a colour (`#rrggbb` or `#rrggbbaa`), or a panic naming `what`:
/// the file is compiled in, so a test catches a bad one.
fn parse_color(value: &Value, what: &str) -> Hsla {
    let text = value
        .as_str()
        .unwrap_or_else(|| panic!("theme.json has {what}"));
    Rgba::try_from(text)
        .unwrap_or_else(|_| panic!("{what} in theme.json is a colour"))
        .into()
}

/// HeroGPUI's `base` theme with the `heroui` tokens of `theme.json`'s
/// `name` section, and the app's shadows.
fn build_theme(name: &str, base: Theme, palette: &Palette) -> Theme {
    let tokens = &file()[name]["heroui"];
    let color = |key: &str| parse_color(&tokens[key], &format!("{name}.heroui.{key}"));
    let pair = |key: &str| {
        (
            parse_color(&tokens[key]["color"], &format!("{name}.heroui.{key}.color")),
            parse_color(
                &tokens[key]["foreground"],
                &format!("{name}.heroui.{key}.foreground"),
            ),
        )
    };
    let tertiary = base.colors.surface_tertiary;
    let mut builder = Theme::builder(name, base)
        .background(color("background"))
        .foreground(color("foreground"))
        .muted(color("muted"))
        .border(color("border"))
        .separator(color("separator"))
        .focus(color("focus"))
        .link(color("link"))
        .backdrop(color("backdrop"))
        .surface_levels(color("surface_secondary"), tertiary);
    let (surface, on_surface) = pair("surface");
    let (overlay, on_overlay) = pair("overlay");
    let (segment, on_segment) = pair("segment");
    let (field, on_field) = pair("field");
    builder = builder
        .surface(surface, on_surface)
        .overlay(overlay, on_overlay)
        .segment(segment, on_segment)
        .field(field, on_field)
        .field_placeholder(color_at(tokens, name, "field", "placeholder"));
    for (key, role) in [
        ("default", Color::Default),
        ("accent", Color::Accent),
        ("success", Color::Success),
        ("warning", Color::Warning),
        ("danger", Color::Danger),
    ] {
        let (fill, text) = pair(key);
        builder = builder.role(role, fill, text);
        if !tokens[key]["hover"].is_null() {
            builder = builder.role_hover(role, color_at(tokens, name, key, "hover"));
        }
    }
    let mut theme = builder
        .components(
            ComponentThemes::default().table(
                ComponentTheme::new(TableStyle::default()).recipe(
                    FLUSH_TABLE,
                    TableStyle::default()
                        .cell_padding_x(px(0.))
                        .cell_padding_y(px(0.))
                        .header_bg(gpui::transparent_black()),
                ),
            ),
        )
        .build();
    theme.layout.surface_shadow = palette.surface_shadow();
    theme.layout.overlay_shadow = palette.overlay_shadow();
    theme.layout.field_shadow = palette.field_shadow();
    theme
}

fn color_at(tokens: &Value, name: &str, key: &str, field: &str) -> Hsla {
    parse_color(&tokens[key][field], &format!("{name}.heroui.{key}.{field}"))
}

/// The app's own colour roles, beside HeroGPUI's tokens.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// A surface raised above a card: an item's name strip, a picker's list.
    pub raised: Hsla,
    /// Text on [`Palette::raised`].
    pub on_raised: Hsla,
    /// A table's header band, set into its card (HeroUI's
    /// `surface-secondary`), under the columns' names.
    pub band: Hsla,
    /// What is current or selected: the open group's icon, a chosen filter.
    pub highlight: Hsla,
    /// A layer of the text's colour over what is hovered.
    pub hover: Hsla,
    /// Every other row of a long list.
    pub stripe: Hsla,
    /// The sidebar's hairline against the page.
    pub sidebar_edge: Hsla,
    /// The chart series, in their fixed order (`chart.1` to `chart.5`).
    pub chart: [Hsla; 5],
    /// A chart's grid lines.
    pub chart_grid: Hsla,
    /// Text colours readable on the surfaces: a loss, a gain, the 3★, the
    /// 5★, the 4★.
    pub red: Hsla,
    pub green: Hsla,
    pub blue: Hsla,
    pub yellow: Hsla,
    pub magenta: Hsla,
    /// A surface's hairline ring and soft drop (HeroUI's `shadow-surface`).
    shadow_ring: Hsla,
    shadow_drop: Hsla,
    shadow_field: Hsla,
    /// A floating surface's wide drop (HeroUI's `shadow-overlay`), none in
    /// the dark theme, where its ring sets it apart.
    shadow_overlay: Hsla,
    /// The corners of a surface set inside another (a tile in a card, a
    /// list in a dialog) and of the small cards: rounder than a control,
    /// less than a card ([`surface_radius`]).
    inner_radius: Pixels,
    /// A 1★ to 5★ tile's two colours, dark then light.
    tiles: [(Hsla, Hsla); 5],
    /// Seven shades of the 5★, 4★ and 3★ chart colours, faintest first
    /// ([`rarity_ramp`]).
    ramps: [[Hsla; RAMP_STEPS]; 3],
}

impl Palette {
    fn surface_shadow(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(0.), self.shadow_ring).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), self.shadow_drop).blur_radius(px(2.)),
        ]
    }

    fn overlay_shadow(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(0.), self.shadow_ring).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(2.), self.shadow_drop).blur_radius(px(8.)),
            BoxShadow::new(px(0.), px(14.), self.shadow_overlay).blur_radius(px(28.)),
        ]
    }

    fn field_shadow(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(0.), self.shadow_field).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(1.), self.shadow_drop).blur_radius(px(2.)),
        ]
    }
}

/// How many shades `theme.json` gives each ramp.
const RAMP_STEPS: usize = 7;

static PALETTES: LazyLock<(Palette, Palette)> = LazyLock::new(|| {
    let palette = |name: &str| {
        let app = &file()[name]["app"];
        let color = |key: &str| parse_color(&app[key], &format!("{name}.app.{key}"));
        let tile = |stars: u8| {
            (
                color(&format!("tile.{stars}")),
                color(&format!("tile.{stars}.light")),
            )
        };
        let ramp = |hue: &str| std::array::from_fn(|step| color(&format!("ramp.{hue}.{step}")));
        Palette {
            raised: color("raised"),
            on_raised: color("on_raised"),
            band: color("band"),
            highlight: color("highlight"),
            hover: color("hover"),
            stripe: color("stripe"),
            sidebar_edge: color("sidebar.edge"),
            chart: std::array::from_fn(|i| color(&format!("chart.{}", i + 1))),
            chart_grid: color("chart.grid"),
            red: color("red"),
            green: color("green"),
            blue: color("blue"),
            yellow: color("yellow"),
            magenta: color("magenta"),
            shadow_ring: color("shadow.ring"),
            shadow_drop: color("shadow.drop"),
            shadow_field: color("shadow.field"),
            shadow_overlay: color("shadow.overlay"),
            inner_radius: px(app["radius.inner"]
                .as_f64()
                .unwrap_or_else(|| panic!("{name} has app.radius.inner"))
                as f32),
            tiles: [tile(1), tile(2), tile(3), tile(4), tile(5)],
            ramps: [ramp("gold"), ramp("purple"), ramp("blue")],
        }
    };
    (palette("light"), palette("dark"))
});

/// The app's own colour roles in the current theme.
pub fn palette(cx: &App) -> &'static Palette {
    if cx.theme().is_dark() {
        &PALETTES.1
    } else {
        &PALETTES.0
    }
}

/// The corners of a field, a button that isn't a pill, a list row: HeroUI's
/// field radius (12 px).
pub fn radius(cx: &App) -> Pixels {
    cx.theme().layout.field_radius
}

/// The corners of a card, a menu, a dialog: HeroUI's container radius
/// (24 px).
pub fn surface_radius(cx: &App) -> Pixels {
    let layout = &cx.theme().layout;
    layout.capped(layout.radius_3xl())
}

/// The corners of a surface set inside a card or a dialog, and of the small
/// cards (an item's): HeroUI rounds what is nested less than what holds it.
pub fn inner_radius(cx: &App) -> Pixels {
    palette(cx).inner_radius
}

/// A surface's edge: a hairline ring and a soft drop of one pixel, in place
/// of a border (cards, the current sidebar entry and segment).
pub fn surface_shadow(cx: &App) -> Vec<BoxShadow> {
    palette(cx).surface_shadow()
}

/// A floating surface's edge (the snackbar): the surface's ring, a soft
/// drop and a wide one (HeroUI's `shadow-overlay`).
pub fn overlay_shadow(cx: &App) -> Vec<BoxShadow> {
    palette(cx).overlay_shadow()
}

/// A text field's edge: a stronger hairline than a surface's, so a white
/// field still reads on a white card (HeroUI's `shadow-field`).
pub fn field_shadow(cx: &App) -> Vec<BoxShadow> {
    palette(cx).field_shadow()
}

/// An item's name or count strip under its picture: the raised surface and
/// its text. Returns (text, fill).
pub fn tile_label(cx: &App) -> (Hsla, Hsla) {
    let palette = palette(cx);
    (palette.on_raised, palette.raised)
}

/// Text and number colour of a rarity: 5★ gold, 4★ purple, 3★ muted.
pub fn rarity(rarity: Rarity, cx: &App) -> Hsla {
    let palette = palette(cx);
    match rarity {
        Rarity::Five => palette.yellow,
        Rarity::Four => palette.magenta,
        Rarity::Three => cx.theme().colors.muted,
    }
}

/// A rarity's colour as a chart series: 5★ gold (`chart.4`), 4★ purple
/// (`chart.3`), 3★ blue (`chart.2`, also the colour of all wishes together).
/// In dark mode they are a step darker than [`rarity`], so the series sit in
/// one lightness band and none outshines the others.
pub fn rarity_chart(rarity: Rarity, cx: &App) -> Hsla {
    let chart = &palette(cx).chart;
    match rarity {
        Rarity::Five => chart[3],
        Rarity::Four => chart[2],
        Rarity::Three => chart[1],
    }
}

/// The background of a wished item's icon: its rarity's tile (3★ blue).
pub fn rarity_tile(rarity: Rarity, cx: &App) -> Background {
    stars_tile(
        match rarity {
            Rarity::Five => 5,
            Rarity::Four => 4,
            Rarity::Three => 3,
        },
        cx,
    )
}

/// `steps` shades of a rarity's chart colour (5★ gold, 4★ purple, 3★ blue)
/// for an ordered set (constellations, levels), faintest first: the most
/// stands out the most from the card, darker in the light theme and lighter in
/// the dark one. Up to seven, spread over `theme.json`'s `ramp.*` shades:
/// one hue, evenly spaced in OKLCH lightness, the faintest at 2:1 against the
/// card, which the dataviz validator checks (`--ordinal`) for 7, 5 and 4
/// steps. Colour is never their only cue: a legend names each.
pub fn rarity_ramp(rarity: Rarity, steps: usize, cx: &App) -> Vec<Hsla> {
    let ramp = &palette(cx).ramps[match rarity {
        Rarity::Five => 0,
        Rarity::Four => 1,
        Rarity::Three => 2,
    }];
    let steps = steps.min(RAMP_STEPS);
    (0..steps)
        .map(|step| ramp[ramp_index(step, steps)])
        .collect()
}

/// Which of the seven shades step `step` of `steps` takes: spread evenly,
/// the first and the last always in (4 steps: 0, 2, 4, 6).
fn ramp_index(step: usize, steps: usize) -> usize {
    let last = RAMP_STEPS - 1;
    match steps {
        0 | 1 => last,
        _ => (step * last + (steps - 1) / 2) / (steps - 1),
    }
}

/// A soft badge colour pair (text, fill) for a rate-up result.
pub fn soft(color: Hsla) -> (Hsla, Hsla) {
    (color, color.opacity(0.16))
}

/// The colour of a 1★ to 5★ thing as text (its stars, a filter): gold,
/// purple, blue, green, grey, each readable on the theme's surfaces.
pub fn stars_color(stars: u8, cx: &App) -> Hsla {
    let palette = palette(cx);
    match stars {
        5 => palette.yellow,
        4 => palette.magenta,
        3 => palette.blue,
        2 => palette.green,
        _ => cx.theme().colors.muted,
    }
}

/// The background of a 1★ to 5★ thing (a material, a character card), as on
/// the game's item cards: its rarity colour, darker at the top left, lighter
/// toward the bottom right. The same in both themes.
pub fn stars_tile(stars: u8, cx: &App) -> Background {
    let (dark, light) = tile_colors(stars, cx);
    linear_gradient(
        150.,
        linear_color_stop(dark, 0.),
        linear_color_stop(light, 1.),
    )
}

fn tile_colors(stars: u8, cx: &App) -> (Hsla, Hsla) {
    let index = usize::from(stars.clamp(1, 5) - 1);
    palette(cx).tiles[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_themes_read() {
        let (light, dark) = &*THEME_PAIR;
        assert!(!light.is_dark());
        assert!(dark.is_dark());
        // The file's accent, not HeroUI's.
        assert_eq!(
            light.colors.accent.color,
            Hsla::from(Rgba::try_from("#006fee").unwrap())
        );
    }

    #[test]
    fn both_palettes_read_with_their_ramps() {
        let (light, dark) = &*PALETTES;
        for palette in [light, dark] {
            for ramp in &palette.ramps {
                // Faintest first: the shades all differ.
                assert!(ramp.windows(2).all(|pair| pair[0] != pair[1]));
            }
        }
    }

    #[test]
    fn a_ramp_spreads_its_steps_over_the_seven_shades() {
        let picks = |steps| (0..steps).map(|s| ramp_index(s, steps)).collect::<Vec<_>>();
        assert_eq!(picks(7), [0, 1, 2, 3, 4, 5, 6]);
        // The subsets the dataviz validator checked.
        assert_eq!(picks(5), [0, 2, 3, 5, 6]);
        assert_eq!(picks(4), [0, 2, 4, 6]);
        assert_eq!(picks(1), [6]);
    }
}
