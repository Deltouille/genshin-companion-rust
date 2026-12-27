//! The account menu, at the navbar's right end as HeroUI Pro's AppLayout has
//! its user's: the selected account's avatar (the profile picture its player
//! chose in the game, once a HoYoLAB sync brought it; else its initial),
//! opening a menu with the account (its name, the nickname in the game, UID
//! and server), Switch Account, Edit This Account and Settings. Switching
//! opens a dialog listing every account.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, Context, FontWeight, ImageSource, IntoElement, ParentElement as _,
    SharedString, Styled as _, WeakEntity, Window, div, px, rems,
};
use herogpui::theme::ActiveTheme as _;
use herogpui::{Popover, PopoverPlacement};
use wish_core::model::{AccountId, AccountProfile};
use wish_ui::IconName as LucideIcon;
use wish_ui::StyledExt as _;
use wish_ui::{Icon, IconName, WindowExt as _};
use wish_ui::{NavItem, avatar, button, dialog_close_footer, format, nav_button};

use super::{Page, Shell};
use crate::app::library::AccountSummary;

/// The account menu's popover, in [`Shell::open_menu`].
const ACCOUNT_MENU: &str = "account-menu-popover";

/// The switch dialog's width, in rems.
const SWITCH_REMS: f32 = 26.;

/// An account's nickname in the game, when it is another name than the
/// account's.
fn nickname(summary: &AccountSummary) -> Option<String> {
    let (account, AccountProfile { nickname, .. }) = (&summary.account, &summary.profile);
    nickname
        .clone()
        .filter(|nickname| *nickname != account.label)
}

/// What an account is besides its name and nickname: its UID and server,
/// those it has.
fn account_detail(summary: &AccountSummary) -> Vec<String> {
    let account = &summary.account;
    let mut detail = Vec::new();
    // An account named after its UID (the default for a game import) shows
    // it once.
    if let Some(uid) = account.uid.as_ref().filter(|uid| **uid != account.label) {
        detail.push(t!("settings-account-uid", uid = uid.as_str()));
    }
    if let Some(server) = account.server {
        detail.push(format::server(server));
    }
    detail
}

impl Shell {
    /// `summary`'s profile picture, once in the image cache (downloaded on
    /// first sight).
    fn picture(&self, summary: &AccountSummary, cx: &App) -> Option<ImageSource> {
        let url = summary.profile.picture.as_deref()?;
        self.library.read(cx).images(cx).player_picture(url)
    }

    /// Shows `id`'s data instead of the selected account's.
    pub fn switch_account(&mut self, id: AccountId, cx: &mut Context<Self>) {
        self.session
            .update(cx, |session, cx| session.select_account(id, cx));
    }

    /// The account menu, or nothing while there is no account.
    pub(super) fn account_menu(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let id = self.session.read(cx).account()?;
        let summary = self.library.read(cx).account(id)?;
        let name = SharedString::from(summary.account.label.clone());
        let detail = account_detail(summary).join(" · ");
        let nickname = nickname(summary);
        let picture = self.picture(summary, cx);
        let label = t!("app-account-menu", name = name.as_ref());
        // HeroUI's: the avatar, 24 px, in a 36 px round ghost button.
        let trigger = button("account-menu")
            .quiet(cx)
            .size_9()
            .px_0()
            .rounded_full()
            .accessibility_label(label.clone())
            .tooltip(label)
            .child(div().size_full().h_flex().justify_center().child(avatar(
                &name,
                picture.clone(),
                px(24.),
                cx,
            )));
        let shell = cx.entity().downgrade();
        let menu = {
            let theme = cx.theme();
            let (muted, rule) = (theme.colors.muted, theme.colors.border);
            // One command: the menu closes, then it runs.
            let item = |key: &str, text: SharedString, icon: Icon, run: Command| {
                let shell = shell.clone();
                NavItem::new(
                    SharedString::from(format!("account-menu-{key}")),
                    text,
                    icon,
                )
                .on_click(move |_, window, cx| {
                    shell
                        .update(cx, |shell, cx| {
                            shell.open_menu = None;
                            cx.notify();
                            run(shell, id, window, cx);
                        })
                        .ok();
                })
            };
            // The account, as HeroUI's menus head a user's: its avatar, its
            // name over its nickname, then its UID and server.
            let head = div()
                .h_flex()
                .gap_3()
                .px_2()
                .py_1p5()
                .child(avatar(&name, picture.clone(), px(32.), cx).text_sm())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .v_flex()
                        .child(
                            div()
                                .truncate()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child(name.clone()),
                        )
                        .children(nickname.clone().map(|nickname| {
                            div().truncate().text_xs().text_color(muted).child(nickname)
                        }))
                        .when(!detail.is_empty(), |this| {
                            this.child(div().text_xs().text_color(muted).child(detail.clone()))
                        }),
                );
            div()
                .v_flex()
                .gap_0p5()
                .child(head)
                .child(div().mx_1().my_1().h(px(1.)).bg(rule))
                .child(item(
                    "switch",
                    t!("app-account-switch").into(),
                    Icon::new(LucideIcon::ArrowLeftRight),
                    |shell, _, window, cx| shell.open_account_switch(window, cx),
                ))
                .child(item(
                    "edit",
                    t!("app-account-edit").into(),
                    Icon::new(LucideIcon::UserPen),
                    |shell, id, window, cx| shell.open_account(Some(id), window, cx),
                ))
                .child(item(
                    "settings",
                    t!("app-nav-settings").into(),
                    Icon::new(IconName::Settings),
                    |shell, _, _, cx| shell.navigate(Page::Settings, cx),
                ))
        };
        let popover_id = SharedString::new_static(ACCOUNT_MENU);
        let open = self.open_menu.as_ref() == Some(&popover_id);
        Some(
            Popover::new(trigger)
                .id(popover_id.clone())
                .is_open(open)
                .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                    this.open_menu = open.then(|| popover_id.clone());
                    cx.notify();
                }))
                .placement(PopoverPlacement::BottomEnd)
                .panel_width(rems(16.).to_pixels(window.rem_size()))
                .padding(px(6.))
                .radius(wish_ui::theme::surface_radius(cx))
                .child(menu)
                .into_any_element(),
        )
    }

    /// Opens Switch Account: every account, the one shown ticked; picking
    /// one shows its data and closes the dialog (the screenshot tool opens
    /// it too).
    pub fn open_account_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        wish_ui::open_dialog(window, cx, move |dialog, window, cx| {
            let rows = shell
                .upgrade()
                .map(|this| this.read(cx).switch_rows(&shell, cx))
                .unwrap_or_default();
            dialog
                .title(t!("app-account-switch-title"))
                .w(window.rem_size() * SWITCH_REMS)
                .child(div().v_flex().gap_0p5().children(rows))
                .footer(dialog_close_footer(t!("app-close")))
        });
    }

    /// Switch Account's rows: each account, 56 px high (its mark, its name
    /// over its UID, server and wishes), then Add an Account.
    fn switch_rows(&self, shell: &WeakEntity<Self>, cx: &App) -> Vec<AnyElement> {
        let theme = cx.theme();
        let round = wish_ui::theme::inner_radius(cx);
        let muted = theme.colors.muted;
        let shown = self.session.read(cx).account();
        let mut rows: Vec<AnyElement> = (self.library.read(cx).accounts().iter())
            .map(|summary| {
                let account = &summary.account;
                let picture = self.picture(summary, cx);
                let id = account.id;
                let current = shown == Some(id);
                let name = account.label.clone();
                let mut detail: Vec<String> = nickname(summary).into_iter().collect();
                detail.extend(account_detail(summary));
                detail.push(t!(
                    "settings-account-wishes",
                    count = summary.analysis.totals().wishes
                ));
                let (fill, text) = if current {
                    (theme.colors.default.color, theme.colors.default.foreground)
                } else {
                    (gpui::transparent_black(), theme.colors.overlay.foreground)
                };
                let label = if current {
                    t!("app-account-shown", name = name.as_str())
                } else {
                    name.clone()
                };
                let shell = shell.clone();
                let row = nav_button(
                    SharedString::from(format!("switch-account-{}", id.0)),
                    text,
                    cx,
                )
                .w_full()
                .h(rems(3.5))
                .px_2()
                .rounded(round)
                .accessibility_label(label)
                .child(
                    div()
                        .w_full()
                        .h_flex()
                        .gap_3()
                        .child(avatar(&name, picture, px(36.), cx).text_sm())
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .v_flex()
                                .items_start()
                                .child(
                                    div()
                                        .w_full()
                                        .truncate()
                                        .text_sm()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(name),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .truncate()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(detail.join(" · ")),
                                ),
                        )
                        .when(current, |this| {
                            this.child(Icon::new(IconName::Check).size_4().flex_shrink_0())
                        }),
                )
                .on_click(move |_, window, cx| {
                    shell
                        .update(cx, |shell, cx| shell.switch_account(id, cx))
                        .ok();
                    window.close_dialog(cx);
                });
                div()
                    .w_full()
                    .rounded(round)
                    .bg(fill)
                    .child(row)
                    .into_any_element()
            })
            .collect();
        let shell = shell.clone();
        rows.push(
            NavItem::new(
                "switch-account-add",
                t!("app-account-add"),
                Icon::new(LucideIcon::Plus),
            )
            .on_click(move |_, window, cx| {
                window.close_dialog(cx);
                shell
                    .update(cx, |shell, cx| shell.open_account(None, window, cx))
                    .ok();
            })
            .into_any_element(),
        );
        rows
    }
}

/// A command of the account menu, on the account it shows.
type Command = fn(&mut Shell, AccountId, &mut Window, &mut Context<Shell>);
