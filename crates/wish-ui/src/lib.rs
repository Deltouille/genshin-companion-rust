//! Genshin Companion's design system, the app's shared layer (like shadcn's `ui/`):
//! its theme and typeface, its icons, number and label formatting, and the
//! presentational components every page uses.
//!
//! Components take plain data and render it; they know nothing of the
//! app's state, which stays in `wish-app`. The look ([`theme`]) follows HeroUI
//! v3: a light grey page, white surfaces edged by a soft shadow, one blue
//! accent for what is current or primary, the Inter typeface, item cards on
//! their rarity tiles; buttons and chips are pills, fields and list rows take
//! [`theme::radius`], surfaces [`theme::surface_radius`], what sits inside them
//! [`theme::inner_radius`].
//!
//! The components are HeroGPUI's (a port of HeroUI v3 to GPUI) wherever it
//! has one, behind the builders the pages have always used: the app calls
//! [`button`], [`picker`], [`input`], [`Segmented`], [`Pager`], [`open_dialog`]…,
//! never HeroGPUI's `Button`, `Select`, `Input` or `Modal` itself, so a
//! HeroGPUI release that renames a builder changes this crate only. Controls
//! are 32 px high with 14 px text.
//!
//! - [`theme`]: the themes (`theme.json`, on HeroGPUI's tokens), the typeface,
//!   the app's own colour roles ([`theme::palette`]), rarity tiles and colours.
//! - [`components`]: the controls and presentational pieces, and the window's
//!   [`Root`], which holds the dialogs.
//! - [`chart`]: area, line and donut charts (HeroGPUI has none).
//! - [`format`](mod@format): numbers, dates, servers and the game's fixed terms in the
//!   current language.
//! - [`axis`]: chart ticks that stay on whole numbers.
//! - `assets`: the icons ([`UiAssets`]).

/// A text of the design system in the current language (see
/// `wish_core::i18n`).
macro_rules! t {
    ($($args:tt)*) => {
        wish_core::tr!($crate::TEXTS, $($args)*)
    };
}

/// The design system's texts.
pub(crate) static TEXTS: std::sync::LazyLock<wish_core::i18n::Texts> =
    std::sync::LazyLock::new(|| wish_core::texts!("ui"));

mod assets;
pub mod axis;
pub mod chart;
pub mod components;
pub mod format;
mod styled;
pub mod theme;

pub use assets::{Icon, IconName, UiAssets, pool_icon};
pub use components::CloseHandler;
pub use components::{
    Button, Dialog, DialogFooter, Donut, DonutSlice, Drawer, DrawerState, InputEvent, InputState,
    MaterialTile, MenuButton, NavGroup, NavItem, PageFrame, Pager, Picker, PickerEvent, PickerItem,
    PickerState, PityPoint, PullLine, Root, Segmented, TextInput, WindowExt, avatar, badge,
    big_number, button, card, card_title, confirm_destructive, dialog_close_footer, dialog_footer,
    drawer_slide, filter_chip, form_dialog, icon_button, input, item_tile, legend, menu_button,
    nav_button, nav_icon, open_dialog, open_pull_list, open_window, outcome_badge, picker,
    pity_bar, pity_chart, pity_gauge, rich_text, snackbar, stat, stat_label, stat_tile,
};
pub use components::{
    Field, Link, RadioGroup, Slider, SliderEvent, SliderState, SliderValue, Switch, Tooltip, field,
    progress, spinner, v_form,
};
pub use styled::{ScrollExt, StyledExt};

use gpui::{App, SharedString};

/// Registers the typeface and the themes (HeroGPUI's, from `theme.json`),
/// and puts HeroGPUI's own texts in the current language. Call it once,
/// before the first window opens.
pub fn init(cx: &mut App) {
    theme::install(cx);
    set_language(wish_core::i18n::language().code(), cx);
}

/// Puts HeroGPUI's own texts (a field's clear button, a dialog's close
/// button) in the language `code` names.
pub fn set_language(code: &str, cx: &mut App) {
    herogpui::i18n::set_locale(SharedString::from(code.to_owned()), cx);
}
