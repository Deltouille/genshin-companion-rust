//! A text field: HeroGPUI's `Input` (HeroUI's field: white, edged by its
//! `field` shadow), 32 px high like a button.
//!
//! HeroGPUI's field reports its changes to a callback on the element; the
//! pages keep a state they subscribe to instead, as before: an
//! [`InputState`] holds the text (`value()` reads it without a context) and
//! emits an [`InputEvent`] when the player types or presses Enter.

use gpui::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, px,
};
use herogpui::InputType;

/// What a field tells its owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputEvent {
    /// The player changed the text.
    Change,
    /// The player pressed Enter in it.
    PressEnter,
}

/// A text field's text and settings. Create it with `cx.new(|cx|
/// InputState::new(window, cx))`, draw it with [`input`].
pub struct InputState {
    inner: Entity<herogpui::InputState>,
    value: SharedString,
    placeholder: Option<SharedString>,
    masked: bool,
    /// The text was set before HeroGPUI's state could take it (a
    /// [`InputState::default_value`]): the next render passes it on.
    unsynced: bool,
}

impl EventEmitter<InputEvent> for InputState {}

impl Focusable for InputState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.inner.focus_handle(cx)
    }
}

impl InputState {
    /// An empty field.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            inner: cx.new(|cx| herogpui::InputState::new(cx)),
            value: SharedString::default(),
            placeholder: None,
            masked: false,
            unsynced: false,
        }
    }

    /// Shown, faded, while it is empty.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Changes what it shows while empty.
    pub fn set_placeholder(
        &mut self,
        text: impl Into<SharedString>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = Some(text.into());
        cx.notify();
    }

    /// The text it starts with.
    pub fn default_value(mut self, text: impl Into<SharedString>) -> Self {
        self.value = text.into();
        self.unsynced = true;
        self
    }

    /// Shows dots instead of the characters (a cookie field).
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// The text in it.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// Replaces the text (no [`InputEvent::Change`]: the player didn't
    /// type it).
    pub fn set_value(
        &mut self,
        text: impl Into<SharedString>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.value = text.into();
        self.unsynced = false;
        let value = self.value.to_string();
        self.inner.update(cx, |inner, _| inner.set_value(value));
        cx.notify();
    }

    /// Puts the keyboard in it.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.inner.focus_handle(cx).focus(window, cx);
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.unsynced) {
            let value = self.value.to_string();
            self.inner.update(cx, |inner, _| inner.set_value(value));
        }
    }
}

/// The field of `state`. Size it as any element (`.w(…)`, `.flex_1()`).
pub fn input(state: &Entity<InputState>, _: &App) -> TextInput {
    TextInput {
        state: state.clone(),
        style: StyleRefinement::default(),
    }
}

/// See [`input`].
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct TextInput {
    state: Entity<InputState>,
    style: StyleRefinement,
}

impl Styled for TextInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TextInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.state.update(cx, |state, cx| state.sync(cx));
        let state = self.state.read(cx);
        let (on_change, on_submit) = (self.state.clone(), self.state.clone());
        let mut field = herogpui::Input::new(&state.inner)
            // As wide as what holds it, unless the caller sizes it.
            .full_width()
            .height(px(32.))
            // As much room as a button's.
            .padding_x(px(16.))
            .on_change(move |text, _, cx| {
                let text = SharedString::from(text.to_string());
                on_change.update(cx, |state, cx| {
                    if state.value != text {
                        state.value = text;
                        cx.emit(InputEvent::Change);
                        cx.notify();
                    }
                });
            })
            .on_submit(move |_, _, cx| {
                on_submit.update(cx, |_, cx| cx.emit(InputEvent::PressEnter));
            });
        if let Some(placeholder) = &state.placeholder {
            field = field.placeholder(placeholder.clone());
        }
        if state.masked {
            field = field.input_type(InputType::Password);
        }
        field.style().refine(&self.style);
        field
    }
}
