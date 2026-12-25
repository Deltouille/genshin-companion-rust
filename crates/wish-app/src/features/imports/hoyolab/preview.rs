//! The other steps: the fetch under way, the preview of what a sync would
//! change (which game account, into which app account, each change), and a
//! failure. The preview's words are `model.rs`'s.

use super::*;

impl HoyolabSync {
    pub(super) fn render_fetching(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .v_flex()
            .gap_3()
            .child(
                div()
                    .h_flex()
                    .gap_2()
                    .child(Spinner::new())
                    .child(t!("hoyolab-asking")),
            )
            .child(
                footer().child(button("cancel-fetch").label(t!("app-cancel")).on_click(
                    cx.listener(|this, _, _, _| {
                        this.control.cancel();
                    }),
                )),
            )
            .into_any_element()
    }

    pub(super) fn render_preview(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let library = self.library.read(cx);
        let (busy, planner) = (library.is_busy(), library.planner().clone());
        let Step::Preview {
            accounts,
            choice,
            targets,
        } = &self.step
        else {
            return div().into_any_element();
        };
        let Some(fetched) = accounts.get(*choice) else {
            return div().into_any_element();
        };
        let target = targets[*choice];
        let Some(chosen) = fetched.choices.get(target) else {
            return div().into_any_element();
        };
        let choices = (accounts.len() > 1).then(|| {
            accounts
                .iter()
                .fold(Segmented::new("hoyolab-account"), |segments, a| {
                    segments.option(t!(
                        "hoyolab-account",
                        nickname = a.account.nickname.as_str(),
                        level = a.account.level
                    ))
                })
                .selected(*choice)
                .on_select(cx.listener(|this, ix: &usize, _, cx| {
                    if let Step::Preview { choice, .. } = &mut this.step {
                        *choice = *ix;
                        cx.notify();
                    }
                }))
        });
        let game = &fetched.account;
        // No account has the UID yet: the player picks where it goes, the
        // account whose wish history is theirs first.
        let destinations = (fetched.choices.len() > 1).then(|| {
            let segments = (fetched.choices.iter())
                .fold(Segmented::new("hoyolab-target"), |segments, choice| {
                    segments.option(model::target_label(&choice.target, game))
                })
                .selected(target)
                .on_select(cx.listener(|this, ix: &usize, _, cx| {
                    if let Step::Preview {
                        choice, targets, ..
                    } = &mut this.step
                    {
                        targets[*choice] = *ix;
                        cx.notify();
                    }
                }));
            div()
                .v_flex()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .child(t!("hoyolab-choose-target", uid = game.uid.as_str())),
                )
                .child(div().h_flex().child(segments))
        });
        let into = model::into(&chosen.target, game);
        let plan = &chosen.plan;
        let lines: Vec<Div> = (model::lines(plan, &planner).into_iter())
            .map(|(sign, text)| {
                div()
                    .h_flex()
                    .gap_2()
                    .child(div().w(rems(1.)).flex_none().child(sign))
                    .child(div().flex_1().min_w_0().child(text))
            })
            .collect();
        let chronicle = model::chronicle(&chosen.records);
        let changes = chosen.changes();
        // What the sync gives the account itself: the game's nickname for a
        // name, the profile picture for an avatar.
        let account_name = (chosen.target.as_ref())
            .map_or_else(|| game.nickname.clone(), |target| target.label.clone());
        let picture = (fetched.picture.as_deref())
            .filter(|_| chosen.new_picture)
            .map(|url| library.images(cx).player_picture(url));
        let renamed = (chosen.renamed.as_ref()).map(|name| {
            t!(
                "hoyolab-renamed",
                account = wish_ui::format::quoted(&account_name),
                name = name.as_str()
            )
        });
        let profile = (renamed.is_some() || picture.is_some()).then(|| {
            let name = chosen.renamed.as_deref().unwrap_or(&account_name);
            div()
                .h_flex()
                .gap_3()
                .text_sm()
                .child(
                    wish_ui::avatar(name, picture.clone().flatten(), gpui_kit::px(32.), cx)
                        .text_sm(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .v_flex()
                        .children(renamed)
                        .when(picture.is_some(), |this| {
                            this.child(t!("hoyolab-new-picture"))
                        }),
                )
        });
        div()
            .v_flex()
            .gap_3()
            .children(choices.map(|choices| div().h_flex().child(choices)))
            .children(destinations)
            .child(div().font_weight(FontWeight::SEMIBOLD).child(t!(
                "hoyolab-heading",
                uid = game.uid.as_str(),
                nickname = game.nickname.as_str(),
                into = into
            )))
            .children(profile)
            .child(div().text_sm().child(model::summary(plan)))
            .when(!chronicle.is_empty(), |this| {
                this.child(
                    div()
                        .v_flex()
                        .gap_1()
                        .text_sm()
                        .children(chronicle)
                        .child(div().text_color(muted).child(t!("hoyolab-chronicle-note"))),
                )
            })
            .when(!lines.is_empty(), |this| {
                this.child(
                    div()
                        .id("hoyolab-changes")
                        .max_h(rems(18.))
                        .overflow_y_scrollbar()
                        .rounded(wish_ui::theme::inner_radius(cx))
                        .bg(theme.muted)
                        .child(div().v_flex().gap_0p5().p_3().text_sm().children(lines)),
                )
            })
            .when(changes == 0, |this| {
                this.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("hoyolab-nothing-new")),
                )
            })
            // What HoYoLAB left unclear, or the game data lacks: said, so a
            // character counted as not ascended, or left out, isn't a puzzle.
            .when(!plan.notes.is_empty(), |this| {
                this.child(div().v_flex().gap_1().text_sm().text_color(muted).children(
                    plan.notes.iter().map(|note| {
                        div()
                            .h_flex()
                            .items_start()
                            .gap_2()
                            .child(Icon::new(IconName::Info).small().flex_none().mt_0p5())
                            .child(div().flex_1().min_w_0().child(note.to_string()))
                    }),
                ))
            })
            .child(
                footer()
                    .child(
                        button("cancel")
                            .label(if changes == 0 {
                                t!("app-close")
                            } else {
                                t!("app-cancel")
                            })
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .when(changes > 0, |this| {
                        this.child(
                            button("apply-hoyolab")
                                .primary()
                                .label(t!("hoyolab-sync"))
                                .loading(busy)
                                .unavailable(busy)
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.apply(window, cx)),
                                ),
                        )
                    }),
            )
            .into_any_element()
    }

    pub(super) fn render_failed(
        &mut self,
        message: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .v_flex()
            .gap_3()
            .child(div().text_sm().child(message))
            .child(
                footer()
                    .child(
                        button("close")
                            .label(t!("app-close"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        button("try-again")
                            .primary()
                            .label(t!("hoyolab-try-again"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.step = Step::Form;
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()
    }
}
