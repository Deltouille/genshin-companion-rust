//! The other controls, on HeroGPUI's: a switch, a slider kept in a state the
//! pages subscribe to, a radio group, a progress bar, a spinner, a link, and
//! the tooltip GPUI shows over any element.
//!
//! Each keeps the builders the pages use, so a HeroGPUI rename stays here.

use std::panic::Location;
use std::rc::Rc;

use gpui::{
    AnyView, App, AppContext as _, Context, ElementId, Entity, EventEmitter, IntoElement,
    ParentElement, Render, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
};
use herogpui::core::Color;
use herogpui::theme::ActiveTheme as _;
use herogpui::{ProgressBar, RadioGroup as HeroRadioGroup, RadioOption, Size, SpinnerSize};

/// An on/off switch, as HeroUI's: the track tinted with the accent when on.
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct Switch {
    inner: herogpui::Switch,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            inner: herogpui::Switch::new(id).size(Size::Sm),
        }
    }

    /// Whether it is on.
    pub fn checked(mut self, on: bool) -> Self {
        self.inner = self.inner.is_selected(on);
        self
    }

    /// Dimmed and inert when `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.is_disabled(disabled);
        self
    }

    /// The text beside it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.label(label.into());
        self
    }

    /// What it turns on, for assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.aria_label(label);
        self
    }

    /// Called with the state a press moves it to.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_change(handler);
        self
    }
}

impl Styled for Switch {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl RenderOnce for Switch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.inner
    }
}

/// A slider's value: one end, or a range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderValue {
    Single(f32),
    Range(f32, f32),
}

impl SliderValue {
    /// Its end: the value of a single slider.
    pub fn end(self) -> f32 {
        match self {
            SliderValue::Single(end) | SliderValue::Range(_, end) => end,
        }
    }
}

impl From<f32> for SliderValue {
    fn from(value: f32) -> Self {
        SliderValue::Single(value)
    }
}

impl From<(f32, f32)> for SliderValue {
    fn from((start, end): (f32, f32)) -> Self {
        SliderValue::Range(start, end)
    }
}

/// What a slider tells its owner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderEvent {
    /// It moved (while dragged, at each step).
    Change(SliderValue),
    /// The player let go of it, or a key moved it.
    Release(SliderValue),
}

/// A slider's scale and value. Create it with `cx.new(|_|
/// SliderState::new().min(…).max(…).step(…).default_value(…))`, draw it with
/// [`Slider::new`].
pub struct SliderState {
    min: f32,
    max: f32,
    step: f32,
    value: SliderValue,
}

impl EventEmitter<SliderEvent> for SliderState {}

impl Default for SliderState {
    fn default() -> Self {
        Self::new()
    }
}

impl SliderState {
    /// From 0 to 100, in steps of 1, at 0.
    pub fn new() -> Self {
        Self {
            min: 0.,
            max: 100.,
            step: 1.,
            value: SliderValue::Single(0.),
        }
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// The value it starts at: one end, or a range (`(from, to)`).
    pub fn default_value(mut self, value: impl Into<SliderValue>) -> Self {
        self.value = value.into();
        self
    }

    pub fn value(&self) -> SliderValue {
        self.value
    }

    /// Moves it (no event: the player didn't).
    pub fn set_value(
        &mut self,
        value: impl Into<SliderValue>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = value.into();
        self.value = match (self.value, value) {
            // A range keeps its start when given only an end.
            (SliderValue::Range(start, _), SliderValue::Single(end)) => {
                SliderValue::Range(start, end)
            }
            _ => value,
        };
        cx.notify();
    }

    fn take(&mut self, values: &[f32], released: bool, cx: &mut Context<Self>) {
        let value = match (self.value, values) {
            (SliderValue::Range(..), [start, end, ..]) => SliderValue::Range(*start, *end),
            (_, [value, ..]) => SliderValue::Single(*value),
            _ => return,
        };
        let changed = value != self.value;
        self.value = value;
        if changed {
            cx.emit(SliderEvent::Change(value));
        }
        if released {
            cx.emit(SliderEvent::Release(value));
        }
        cx.notify();
    }
}

/// The slider of a [`SliderState`], as HeroUI's: a thin track filled with the
/// accent up to the thumb (between the two of a range).
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct Slider {
    state: Entity<SliderState>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Slider {
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// What it sets, for assistive technology.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Slider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui::Refineable as _;
        let state = self.state.read(cx);
        let id = ElementId::from(("slider", self.state.entity_id().as_u64()));
        let values: Vec<f32> = match state.value {
            SliderValue::Single(value) => vec![value],
            SliderValue::Range(start, end) => vec![start, end],
        };
        let (on_change, on_end) = (self.state.clone(), self.state.clone());
        let mut slider = herogpui::Slider::new(id, values[0])
            .min_value(state.min)
            .max_value(state.max)
            .step(state.step)
            .values(values)
            .on_change_all(move |values, _, cx| {
                on_change.update(cx, |state, cx| state.take(values, false, cx));
            })
            .on_change_end_all(move |values, _, cx| {
                on_end.update(cx, |state, cx| state.take(values, true, cx));
            });
        if let Some(label) = self.label {
            slider = slider.aria_label(label);
        }
        slider.style().refine(&self.style);
        slider
    }
}

/// A choice of one among a few, as HeroUI's radio group: a column of
/// options, the chosen one's circle filled with the accent.
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct RadioGroup {
    id: ElementId,
    options: Vec<SharedString>,
    selected: Option<usize>,
    on_change: Option<OnIndex>,
}

type OnIndex = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            selected: None,
            on_change: None,
        }
    }

    /// The options, in order.
    pub fn children(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.options.extend(labels.into_iter().map(Into::into));
        self
    }

    /// The option chosen.
    pub fn selected_index(mut self, ix: Option<usize>) -> Self {
        self.selected = ix;
        self
    }

    /// Called with the index of the option chosen.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let options = self
            .options
            .into_iter()
            .enumerate()
            .map(|(ix, label)| RadioOption::new(label).value(ix.to_string()))
            .collect();
        let mut group = HeroRadioGroup::new(self.id, options)
            .value(self.selected.map(|ix| ix.to_string()).unwrap_or_default());
        if let Some(on_change) = self.on_change {
            group = group.on_change(move |value, window, cx| {
                if let Ok(ix) = value.parse::<usize>() {
                    on_change(&ix, window, cx);
                }
            });
        }
        group
    }
}

/// A bar filling with the accent as work advances, from 0 to 100.
pub fn progress(
    id: impl Into<ElementId>,
    percent: f32,
    label: impl Into<SharedString>,
) -> ProgressBar {
    ProgressBar::new(id)
        .value(percent)
        .min_value(0.)
        .max_value(100.)
        .size(Size::Sm)
        .color(Color::Accent)
        .aria_label(label)
}

/// A small turning ring: work under way.
#[track_caller]
pub fn spinner() -> herogpui::Spinner {
    let at = Location::caller();
    herogpui::Spinner::new(ElementId::Name(
        format!("spinner:{}:{}", at.file(), at.line()).into(),
    ))
    .size(SpinnerSize::Sm)
}

/// A link to a web page, in the link colour, opening in the browser.
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct Link {
    inner: herogpui::Link,
}

impl Link {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            inner: herogpui::Link::new(id),
        }
    }

    /// The page it opens.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.inner = self.inner.href(url);
        self
    }

    /// Its text.
    pub fn child(mut self, text: impl Into<SharedString>) -> Self {
        self.inner = self.inner.label(text);
        self
    }
}

impl Styled for Link {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl RenderOnce for Link {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.inner
    }
}

/// The tooltip GPUI shows over an element (`.tooltip(|window, cx|
/// Tooltip::new(text).build(window, cx))`): a short text on the floating
/// surface, as HeroUI's tooltips. A button takes its tooltip from
/// `Button::tooltip` instead.
pub struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }

    /// The view GPUI's `tooltip` asks for.
    pub fn build(self, _: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| self).into()
    }
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = &cx.theme().colors;
        div()
            .font_family(crate::theme::FONT)
            .max_w(gpui::rems(20.))
            .px_2p5()
            .py_1()
            .rounded(crate::theme::inner_radius(cx) / 2.)
            .bg(colors.overlay.background)
            .text_color(colors.overlay.foreground)
            .text_xs()
            .shadow(crate::theme::overlay_shadow(cx))
            .child(self.text.clone())
    }
}

/// A form's fields, one under the other.
pub fn v_form() -> gpui::Div {
    use crate::StyledExt as _;
    div().v_flex().gap_4()
}

/// A field of a form, as HeroUI's: its label above (14 px medium), the
/// control, then a line of help in the muted colour.
pub fn field() -> Field {
    Field {
        label: None,
        description: None,
        children: Vec::new(),
    }
}

/// See [`field`].
#[derive(IntoElement)]
#[must_use = "a component draws only once it is a child of an element"]
pub struct Field {
    label: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<gpui::AnyElement>,
}

impl Field {
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
}

impl ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Field {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use crate::StyledExt as _;
        let muted = cx.theme().colors.muted;
        div()
            .v_flex()
            .gap_1p5()
            .children(self.label.map(|label| {
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(label)
            }))
            .children(self.children)
            .children(
                self.description
                    .map(|text| div().text_xs().text_color(muted).child(text)),
            )
    }
}
