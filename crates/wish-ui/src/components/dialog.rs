//! The window's root, and the dialogs it opens over the page.
//!
//! HeroGPUI's `Modal` is a component its owner draws while it is open; the
//! pages open a dialog from a click instead, with what to draw in it
//! ([`open_dialog`]). [`Root`] is the window's root view: it draws the page,
//! then the dialogs opened over it as `Modal`s (HeroUI's: the dimmed
//! backdrop, the white panel, Escape closing it), the last one on top.
//!
//! A dialog's builder runs at every render, so what it shows stays live. Its
//! footer is a [`DialogFooter`]: Cancel ([`dialog_footer`]) or Close
//! ([`dialog_close_footer`]) close it, the action runs the dialog's
//! [`Dialog::on_ok`], which says whether it closes. Enter runs `on_ok` too,
//! so a dialog that removes or replaces data asks with
//! [`confirm_destructive`], where Enter only closes.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AppContext as _, ClickEvent, Context, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, ParentElement, Pixels, Render, SharedString, Styled as _,
    Window, WindowHandle, WindowOptions, div,
};
use herogpui::theme::ActiveTheme as _;
use herogpui::{DialogRole, Modal, app_focus_root};

use super::controls::{Button, button};
use crate::StyledExt as _;

type Build = Rc<dyn Fn(Dialog, &mut Window, &mut App) -> Dialog>;
type OnOk = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) -> bool>;
type WindowAction = Box<dyn Fn(gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div>>;

/// What a dialog shows: built anew at each render by the closure given to
/// [`open_dialog`].
#[must_use = "a dialog shows what its builder returns"]
pub struct Dialog {
    title: Option<SharedString>,
    description: Option<SharedString>,
    width: Option<Pixels>,
    children: Vec<AnyElement>,
    footer: Option<DialogFooter>,
    on_ok: Option<OnOk>,
    closes_outside: bool,
    alert: bool,
}

impl Dialog {
    fn new() -> Self {
        Self {
            title: None,
            description: None,
            width: None,
            children: Vec::new(),
            footer: None,
            on_ok: None,
            closes_outside: true,
            alert: false,
        }
    }

    /// The title, in the dialog's head.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A line under the title, in the muted text colour.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// The panel's width (28 rem by default, HeroUI's medium modal).
    pub fn w(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The buttons along its foot.
    pub fn footer(mut self, footer: DialogFooter) -> Self {
        self.footer = Some(footer);
        self
    }

    /// What the footer's action (and Enter) does: `true` closes the dialog,
    /// `false` keeps it open (on an error the dialog shows).
    pub fn on_ok(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_ok = Some(Rc::new(handler));
        self
    }

    /// Whether a click on the backdrop closes it (it does by default).
    pub fn overlay_closable(mut self, closes: bool) -> Self {
        self.closes_outside = closes;
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A dialog's buttons, at its foot, right-aligned.
#[must_use = "a footer shows once a dialog takes it"]
pub struct DialogFooter {
    buttons: Vec<FooterButton>,
}

enum FooterButton {
    /// Closes the dialog, then runs its own click if it has one.
    Close(Button),
    /// Runs the dialog's `on_ok`.
    Action(Button),
    /// Does what its own click says.
    Plain(Button),
}

impl DialogFooter {
    fn new() -> Self {
        Self {
            buttons: Vec::new(),
        }
    }
}

/// A dialog's footer with the app's buttons: Cancel, which closes the dialog,
/// then `action`, which runs the dialog's `on_ok` (`button(…).primary()`).
/// Enter runs `on_ok` too, so a dialog that removes or replaces data uses
/// [`confirm_destructive`] instead.
pub fn dialog_footer(action: Button) -> DialogFooter {
    let mut footer = DialogFooter::new();
    footer
        .buttons
        .push(FooterButton::Close(button("cancel").label(t!("ui-cancel"))));
    footer.buttons.push(FooterButton::Action(action));
    footer
}

/// A dialog's footer with one button, `label`, which closes it.
pub fn dialog_close_footer(label: impl Into<SharedString>) -> DialogFooter {
    let mut footer = DialogFooter::new();
    footer
        .buttons
        .push(FooterButton::Close(button("close").label(label)));
    footer
}

/// A dialog the player types or picks values in: a click outside it doesn't
/// close it, since that would lose what was entered without a word. Escape and
/// Cancel still do.
pub fn form_dialog(dialog: Dialog) -> Dialog {
    dialog.overlay_closable(false)
}

/// Opens a dialog over the page: `build` says what it shows, at each render.
pub fn open_dialog(
    window: &mut Window,
    cx: &mut App,
    build: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
) {
    window.open_dialog(cx, build);
}

/// Asks before something that removes or replaces data: `title`, what will
/// happen (`description`), Cancel and a danger button labelled `action`,
/// which runs `confirmed` and closes the dialog.
///
/// Enter only closes it: a key pressed out of habit keeps the data. Escape
/// closes it too, and a click outside doesn't: alert dialogs never close from
/// the backdrop.
pub fn confirm_destructive(
    window: &mut Window,
    cx: &mut App,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    action: impl Into<SharedString>,
    confirmed: impl Fn(&mut Window, &mut App) + 'static,
) {
    let (title, description, action) = (title.into(), description.into(), action.into());
    let confirmed = Rc::new(confirmed);
    let build: Build = Rc::new(move |dialog: Dialog, _: &mut Window, _: &mut App| {
        let confirmed = confirmed.clone();
        let mut footer = DialogFooter::new();
        footer
            .buttons
            .push(FooterButton::Close(button("cancel").label(t!("ui-cancel"))));
        footer.buttons.push(FooterButton::Plain(
            button("confirm")
                .danger()
                .label(action.clone())
                .on_click(move |_, window, cx| {
                    confirmed(window, cx);
                    window.close_dialog(cx);
                }),
        ));
        let mut dialog = dialog
            .title(title.clone())
            .description(description.clone())
            .footer(footer)
            // Enter: close, keeping everything.
            .on_ok(|_, _, _| true)
            .overlay_closable(false);
        dialog.alert = true;
        dialog
    });
    Root::update(window, cx, |root, window, cx| root.open(build, window, cx));
}

/// Dialogs on a window whose root is a [`Root`].
pub trait WindowExt {
    /// Opens a dialog: see [`open_dialog`].
    fn open_dialog(
        &mut self,
        cx: &mut App,
        build: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
    );

    /// Closes the dialog on top.
    fn close_dialog(&mut self, cx: &mut App);

    /// Whether a dialog is open.
    fn has_active_dialog(&mut self, cx: &mut App) -> bool;
}

impl WindowExt for Window {
    fn open_dialog(
        &mut self,
        cx: &mut App,
        build: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
    ) {
        let build: Build = Rc::new(build);
        Root::update(self, cx, |root, window, cx| root.open(build, window, cx));
    }

    fn close_dialog(&mut self, cx: &mut App) {
        Root::update(self, cx, |root, window, cx| root.close_top(window, cx));
    }

    fn has_active_dialog(&mut self, cx: &mut App) -> bool {
        Root::of(self).is_some_and(|root| !root.read(cx).dialogs.is_empty())
    }
}

/// Opens a window whose root view is a [`Root`] around `build`'s view.
pub fn open_window<V: Render + 'static>(
    options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> gpui::Task<gpui::Result<WindowHandle<Root>>> {
    cx.open_window(options, move |window, cx| {
        let view = build(window, cx);
        cx.new(|cx| Root::new(view, window, cx))
    })
}

struct OpenDialog {
    /// Tells its `Modal`'s state apart from the others'.
    key: usize,
    build: Build,
    /// What had the keyboard before it opened, given it back when it closes.
    restore: Option<FocusHandle>,
}

/// The window's root view: the page, the base text style (Inter, the
/// theme's text colour on its page colour), and the dialogs over it.
pub struct Root {
    view: AnyView,
    /// Actions handled for the whole window (see [`Root::on_window_action`]).
    window_actions: Vec<WindowAction>,
    dialogs: Vec<OpenDialog>,
    opened: usize,
}

impl Root {
    /// The root around `view`.
    pub fn new(view: impl Into<AnyView>, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            view: view.into(),
            window_actions: Vec::new(),
            dialogs: Vec::new(),
            opened: 0,
        }
    }

    /// Handles `A` for the whole window, wherever the keyboard is: an action
    /// sent from the menu bar goes up from what has the focus, and HeroGPUI's
    /// focus root (the root's own element) takes the focus when what had it
    /// leaves the tree, so a handler on the page's element alone can miss it.
    /// A handler under the focus that takes it first still does.
    pub fn on_window_action<A: gpui::Action>(
        mut self,
        handler: impl Fn(&A, &mut Window, &mut App) + 'static,
    ) -> Self {
        let handler = Rc::new(handler);
        self.window_actions.push(Box::new(move |root| {
            let handler = handler.clone();
            root.on_action(move |action: &A, window, cx| handler(action, window, cx))
        }));
        self
    }

    /// The window's root, if it is one.
    pub fn of(window: &Window) -> Option<Entity<Root>> {
        window.root::<Root>().flatten()
    }

    /// Runs `f` on the window's root (nothing when the root isn't one).
    pub fn update(
        window: &mut Window,
        cx: &mut App,
        f: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>),
    ) {
        if let Some(root) = Self::of(window) {
            root.update(cx, |root, cx| f(root, window, cx));
        }
    }

    fn open(&mut self, build: Build, window: &mut Window, cx: &mut Context<Self>) {
        self.opened += 1;
        self.dialogs.push(OpenDialog {
            key: self.opened,
            build,
            restore: window.focused(cx),
        });
        cx.notify();
    }

    fn close_top(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(focus) = self.dialogs.pop().and_then(|closed| closed.restore) {
            focus.focus(window, cx);
        }
        cx.notify();
    }

    /// Runs the top dialog's `on_ok`, and closes it when it says so.
    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(top) = self.dialogs.last() else {
            return;
        };
        let dialog = (top.build)(Dialog::new(), window, cx);
        if let Some(on_ok) = dialog.on_ok {
            let event = ClickEvent::default();
            if on_ok(&event, window, cx) {
                self.close_top(window, cx);
            }
        }
    }

    fn render_dialog(
        &self,
        open: &OpenDialog,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let dialog = (open.build)(Dialog::new(), window, cx);
        let root = cx.entity().downgrade();
        let muted = cx.theme().colors.muted;
        let width = dialog.width.unwrap_or(window.rem_size() * 28.);
        let mut modal = Modal::new()
            .id(("dialog", open.key))
            .is_open(true)
            .panel_width(width)
            .is_dismissible(dialog.closes_outside)
            .role(if dialog.alert {
                DialogRole::AlertDialog
            } else {
                DialogRole::Dialog
            })
            .on_close({
                let root = root.clone();
                move |_, window, cx| {
                    root.update(cx, |root, cx| root.close_top(window, cx)).ok();
                }
            });
        if let Some(title) = dialog.title {
            modal = modal.title(title);
        }
        let body = div()
            .v_flex()
            .gap_3()
            .text_sm()
            .children(
                dialog
                    .description
                    .map(|text| div().text_color(muted).child(text)),
            )
            .children(dialog.children);
        modal = modal.child(body);
        if let Some(footer) = dialog.footer {
            let on_ok = dialog.on_ok;
            for (ix, footer_button) in footer.buttons.into_iter().enumerate() {
                let root = root.clone();
                let button = match footer_button {
                    FooterButton::Close(button) => button.on_click(move |_, window, cx| {
                        root.update(cx, |root, cx| root.close_top(window, cx)).ok();
                    }),
                    FooterButton::Action(button) => {
                        let on_ok = on_ok.clone();
                        button.on_click(move |event, window, cx| {
                            let close = on_ok.as_ref().is_none_or(|on_ok| on_ok(event, window, cx));
                            if close {
                                root.update(cx, |root, cx| root.close_top(window, cx)).ok();
                            }
                        })
                    }
                    FooterButton::Plain(button) => button,
                };
                modal = modal.footer_child(div().id(("dialog-button", ix)).child(button));
            }
        }
        modal.into_any_element()
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = &cx.theme().colors;
        let (page, text) = (colors.background, colors.foreground);
        let dialogs: Vec<AnyElement> = self
            .dialogs
            .iter()
            .map(|open| self.render_dialog(open, window, cx))
            .collect();
        let root = div()
            .id("root")
            .size_full()
            .font_family(crate::theme::FONT)
            .bg(page)
            .text_color(text)
            .on_key_down(cx.listener(|root, event: &gpui::KeyDownEvent, window, cx| {
                let keystroke = &event.keystroke;
                if keystroke.key == "enter"
                    && !keystroke.modifiers.modified()
                    && !root.dialogs.is_empty()
                {
                    root.confirm(window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(self.view.clone())
            .children(dialogs);
        let root = self.window_actions.iter().fold(root, |root, add| add(root));
        app_focus_root(root, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Context, IntoElement, Render, Styled as _, TestAppContext,
        VisualTestContext, Window, div,
    };

    use super::{Root, WindowExt as _, confirm_destructive};

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }

    /// A window with a destructive confirmation open, and how many times its
    /// action ran.
    fn confirmation(cx: &mut TestAppContext) -> (&mut VisualTestContext, Rc<Cell<u32>>) {
        cx.update(|cx| {
            crate::init(cx);
            cx.set_reduce_motion(true);
        });
        let (_, cx) = cx.add_window_view(|window, cx| {
            let page = cx.new(|_| Page);
            Root::new(page, window, cx)
        });
        let ran = Rc::new(Cell::new(0));
        let count = ran.clone();
        cx.update(|window, cx| {
            confirm_destructive(window, cx, "Remove?", "It goes.", "Remove", move |_, _| {
                count.set(count.get() + 1)
            })
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.draw(cx).clear(cx));
        (cx, ran)
    }

    #[gpui::test]
    fn enter_in_a_destructive_confirmation_keeps_the_data(app: &mut TestAppContext) {
        let (cx, ran) = confirmation(app);
        assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(ran.get(), 0, "Enter ran the destructive action");
        assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    }

    #[gpui::test]
    fn escape_closes_a_destructive_confirmation(app: &mut TestAppContext) {
        let (cx, ran) = confirmation(app);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(ran.get(), 0);
        assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    }
}
