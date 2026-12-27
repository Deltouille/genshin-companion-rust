//! An account's mark, as HeroUI's avatar: the player's profile picture in a
//! circle, or the first letter of the account's name.

use crate::Icon;
use crate::IconName;
use crate::StyledExt as _;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, Div, FontWeight, ImageSource, ObjectFit, ParentElement as _, Pixels, Styled as _,
    StyledImage as _, div, img,
};
use herogpui::theme::ActiveTheme as _;

/// A circle `size` wide: `picture` (the profile picture chosen in the game)
/// filling it, on the grey fill while it loads; without one, `name`'s first
/// letter in white 12 px semibold on the accent (over 4.5:1), a larger
/// circle taking a larger text size from its caller. A name that starts with
/// no letter (an account named after its UID) shows a person instead of a
/// digit.
pub fn avatar(name: &str, picture: Option<ImageSource>, size: Pixels, cx: &App) -> Div {
    let theme = cx.theme();
    let circle = div()
        .size(size)
        .flex_shrink_0()
        .h_flex()
        .justify_center()
        .rounded_full()
        .overflow_hidden();
    if let Some(picture) = picture {
        return circle
            .bg(theme.colors.default.color)
            .child(img(picture).size_full().object_fit(ObjectFit::Cover));
    }
    let initial: Option<String> = name
        .chars()
        .next()
        .filter(|c| c.is_alphabetic())
        .map(|c| c.to_uppercase().collect());
    circle
        .bg(theme.colors.accent.color)
        .text_color(theme.colors.accent.foreground)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .map(|this| match initial {
            Some(initial) => this.child(initial),
            None => this.child(Icon::new(IconName::UserRound).size(size * 0.6)),
        })
}
