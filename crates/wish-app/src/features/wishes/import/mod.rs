//! Import flow: pick a file, read and check it in the background, preview
//! it, and write it only once the user confirms.

mod game;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::app::notices::{Notice, notify};
use gpui_kit::base::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, IconName};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, Entity, Focusable as _, FontWeight, IntoElement,
    ParentElement as _, PathPromptOptions, SharedString, Styled as _, Subscription, Window, div,
};
use wish_core::import::{ImportBatch, ImportReport, PreparedImport};
use wish_core::model::Pool;

use crate::app::library::{LoadState, file_name};
use crate::app::{Library, Session};
use crate::shell::{ImportFile, ImportFromGame};
use game::{GameImport, GameImportEvent};
use wish_ui::{button, dialog_close_footer, dialog_footer, form_dialog, format};

/// The import flow, started by the Import buttons, the menu and Ctrl/Cmd+O
/// (the [`ImportFile`] and [`ImportFromGame`] actions, which the shell
/// forwards here).
///
/// A service rather than a page: it has no view of its own and opens its
/// dialogs over whatever page is shown, so the shell owns it, not a page.
/// It holds the library (to read and write) and the session (the account a
/// spreadsheet without a UID goes to, the account to show once imported,
/// and the one flow in progress).
pub struct ImportFlow {
    library: Entity<Library>,
    session: Entity<Session>,
    /// Events of the open "Import from the game" dialog.
    game_import_events: Option<Subscription>,
}

impl ImportFlow {
    pub fn new(session: Entity<Session>, cx: &App) -> Self {
        Self {
            library: session.read(cx).library().clone(),
            session,
            game_import_events: None,
        }
    }

    /// Asks for a file, reads and checks it in the background, then previews it.
    pub fn import_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library.read(cx);
        if !matches!(library.state(), LoadState::Ready) || library.is_busy() {
            return;
        }
        let target = self.session.read(cx).account();
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from(t!("import-prompt"))),
        });
        let flow = cx.spawn_in(window, async move |this, cx| {
            let path = match picked.await {
                Ok(Ok(Some(mut paths))) => paths.pop(),
                Ok(Err(err)) => {
                    this.update_in(cx, |_, _, cx| {
                        notify(Notice::failure(t!("import-file-picker-failed"), &err), cx);
                    })
                    .ok();
                    None
                }
                Ok(Ok(None)) | Err(_) => None,
            };
            let Some(path) = path else { return };
            let name = file_name(&path);

            let Ok(prepare) = this.update(cx, |this, cx| {
                this.library
                    .update(cx, |library, cx| library.prepare_import(path, target, cx))
            }) else {
                return;
            };
            let prepared = prepare.await;
            this.update_in(cx, |this, window, cx| match prepared {
                Ok(prepared) => this.open_preview(name, prepared, window, cx),
                Err(err) => open_message(
                    t!("import-read-failed", name = format::quoted(&name)),
                    format!("{err:#}"),
                    window,
                    cx,
                ),
            })
            .ok();
        });
        self.session
            .update(cx, |session, _| session.start_flow(flow));
    }

    fn open_preview(
        &mut self,
        name: String,
        prepared: PreparedImport,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let import = cx.entity().downgrade();
        let prepared = Rc::new(prepared);
        let title = SharedString::from(t!("import-title", name = format::quoted(&name)));
        wish_ui::open_dialog(window, cx, move |dialog, _, cx| {
            let on_ok = {
                let (import, prepared) = (import.clone(), prepared.clone());
                move |_: &_, window: &mut Window, cx: &mut App| {
                    let batch = prepared.batch.clone();
                    import
                        .update(cx, |import, cx| import.apply_import(batch, window, cx))
                        .ok();
                    true
                }
            };
            dialog
                .title(title.clone())
                .child(preview(&prepared, cx))
                .footer(dialog_footer(
                    button("confirm-import")
                        .primary()
                        .label(t!("import-button")),
                ))
                .on_ok(on_ok)
        });
    }

    /// Opens "Import from the game" (find or paste the link, fetch, preview).
    pub fn import_from_game(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.library.read(cx).state(), LoadState::Ready) {
            return;
        }
        let view = cx.new(|cx| GameImport::new(self.library.clone(), window, cx));
        self.game_import_events =
            Some(
                cx.subscribe_in(&view, window, |this, _, event, window, cx| {
                    let GameImportEvent::Imported(report) = event;
                    this.show_report(None, report, window, cx);
                }),
            );

        let input = view.read(cx).input().clone();
        let focus_once = Cell::new(true);
        wish_ui::open_dialog(window, cx, move |dialog, window, cx| {
            if focus_once.replace(false) {
                input.focus_handle(cx).focus(window, cx);
            }
            form_dialog(dialog)
                .title(t!("import-game-title"))
                .child(view.clone())
        });
    }

    fn apply_import(&mut self, batch: ImportBatch, window: &mut Window, cx: &mut Context<Self>) {
        let name = batch.detail.clone().unwrap_or_default();
        let task = self
            .library
            .update(cx, |library, cx| library.apply_import(batch, cx));
        let flow = cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            this.update_in(cx, |this, window, cx| match result {
                Ok(report) => this.show_report(Some(&name), &report, window, cx),
                Err(err) => open_message(
                    t!("import-failed", name = format::quoted(&name)),
                    format!("{err:#}\n\n{}", t!("import-nothing-changed")),
                    window,
                    cx,
                ),
            })
            .ok();
        });
        self.session
            .update(cx, |session, _| session.start_flow(flow));
    }

    /// Reports a finished import: of the file named `file`, or from the
    /// game.
    fn show_report(
        &mut self,
        file: Option<&str>,
        report: &ImportReport,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Show what was just imported.
        if let Some(first) = report.accounts.first() {
            let id = first.account.id;
            self.session
                .update(cx, |session, cx| session.select_account(id, cx));
        }

        let added = report.added();
        let linked: u32 = report.accounts.iter().map(|a| a.linked).sum();
        let headline = if added == 0 && linked == 0 {
            match file {
                Some(name) => t!("import-nothing-new-file", name = format::quoted(name)),
                None => t!("import-nothing-new-game"),
            }
        } else if added == 0 {
            t!("import-linked-only", count = linked)
        } else {
            t!("import-added", count = added)
        };
        // What a snapshot's characters, weapons, plan and inventory changed.
        let extras = report
            .accounts
            .iter()
            .map(|a| a.extras.changes())
            .sum::<u32>();
        let headline = if extras > 0 {
            t!("import-with-extras", headline = headline, count = extras)
        } else {
            headline
        };
        if report.warnings.is_empty() {
            notify(Notice::done(headline), cx);
        } else {
            open_message(headline, report.warnings.join("\n\n"), window, cx);
        }
    }
}

/// What the file holds, before anything is written.
fn preview(prepared: &PreparedImport, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let accounts = prepared.batch.accounts.iter().map(|account| {
        let mut per_pool: BTreeMap<Pool, u32> = BTreeMap::new();
        for wish in &account.wishes {
            *per_pool.entry(wish.pool()).or_default() += 1;
        }
        let pools = per_pool
            .iter()
            .map(|(pool, count)| format!("{} {}", pool.display_name(), format::count(*count)))
            .collect::<Vec<_>>()
            .join(" · ");
        let mut heading = account.label.clone();
        if let Some(uid) = &account.uid {
            heading = format!("{heading} · UID {uid}");
        }
        // A snapshot's characters, weapons, plan and inventory.
        let extras = &account.extras;
        let materials = extras.inventory.materials.len() + extras.inventory.named.len();
        let carried: Vec<String> = [
            (
                extras.characters.len(),
                t!("import-characters", count = extras.characters.len()),
            ),
            (
                extras.weapons.len(),
                t!("import-weapons", count = extras.weapons.len()),
            ),
            (
                extras.plan.len(),
                t!("import-plan-entries", count = extras.plan.len()),
            ),
            (materials, t!("import-materials", count = materials)),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(_, text)| text)
        .collect();
        div()
            .v_flex()
            .gap_1()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(heading))
            .child(div().text_sm().child(pools))
            .when(!carried.is_empty(), |this| {
                this.child(
                    div()
                        .text_sm()
                        .child(t!("import-carried", list = carried.join(", "))),
                )
            })
    });

    let check = prepared.paimon_check.as_ref().map(|check| {
        let (text, color) = if check.matches() {
            (
                t!("import-check-match", count = check.checked),
                theme.muted_foreground,
            )
        } else {
            (
                t!(
                    "import-check-differ",
                    differ = check.differences.len(),
                    checked = check.checked
                ),
                theme.warning,
            )
        };
        div().text_sm().text_color(color).child(text)
    });

    div()
        .v_flex()
        .gap_4()
        .children(accounts)
        .children(check)
        .children(prepared.batch.warnings.iter().map(|warning| {
            div()
                .text_sm()
                .text_color(theme.warning)
                .child(warning.clone())
        }))
        .child(
            div()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(t!("import-preview-help")),
        )
}

/// A dialog that reports something and only needs acknowledging.
fn open_message(title: String, message: String, window: &mut Window, cx: &mut App) {
    let (title, message) = (SharedString::from(title), SharedString::from(message));
    wish_ui::open_dialog(window, cx, move |dialog, _, _| {
        dialog
            .title(title.clone())
            .child(div().text_sm().child(message.clone()))
            .footer(dialog_close_footer(t!("import-ok")))
    });
}

/// "Import file…": sends the [`ImportFile`] action, so it works the same
/// from any page and from the menu.
pub fn import_file_button(busy: bool) -> Button {
    button("import")
        .label(t!("import-file-button"))
        .icon(IconName::FolderOpen)
        .loading(busy)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(ImportFile), cx))
}

/// "Import from game…": sends the [`ImportFromGame`] action.
pub fn import_game_button() -> Button {
    button("import-game")
        .label(t!("import-game-button"))
        .icon(IconName::RefreshCw)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(ImportFromGame), cx))
}
