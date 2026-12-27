//! Presentational building blocks shared by the pages. Each takes plain data
//! and the theme; none reads or changes app state.

mod avatar;
mod badge;
mod card;
mod controls;
mod dialog;
mod donut;
mod drawer;
mod input;
mod item_tile;
mod legend;
mod material_tile;
mod nav_group;
mod nav_item;
mod page_frame;
mod pager;
mod picker;
mod pity_chart;
mod pull_list;
mod rich_text;
mod segmented;
mod snackbar;
mod stat;
mod widgets;

pub use avatar::avatar;
pub use badge::{badge, outcome_badge};
pub use card::{card, card_title};
pub use controls::{Button, button, filter_chip, icon_button};
pub use dialog::{
    Dialog, DialogFooter, Root, WindowExt, confirm_destructive, dialog_close_footer, dialog_footer,
    form_dialog, open_dialog, open_window,
};
pub use donut::{Donut, DonutSlice};
pub use drawer::{CloseHandler, Drawer, DrawerState, drawer_slide};
pub use input::{InputEvent, InputState, TextInput, input};
pub use item_tile::item_tile;
pub use legend::legend;
pub use material_tile::MaterialTile;
pub use nav_group::NavGroup;
pub use nav_item::{NavItem, nav_button, nav_icon};
pub use page_frame::PageFrame;
pub use pager::Pager;
pub use picker::{MenuButton, Picker, PickerEvent, PickerItem, PickerState, menu_button, picker};
pub use pity_chart::{PityPoint, pity_chart};
pub use pull_list::{PullLine, open_pull_list};
pub use rich_text::rich_text;
pub use segmented::Segmented;
pub use snackbar::snackbar;
pub use stat::{big_number, pity_bar, pity_gauge, stat, stat_label, stat_tile};
pub use widgets::{
    Field, Link, RadioGroup, Slider, SliderEvent, SliderState, SliderValue, Switch, Tooltip, field,
    progress, spinner, v_form,
};
