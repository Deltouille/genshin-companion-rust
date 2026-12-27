//! The charts the pages draw: areas, lines with dots, donuts. HeroGPUI has
//! no charts, so they are drawn here on GPUI's canvas, after the rules the
//! dataviz checks hold the app to: 2 px lines, 8 px dots ringed with the
//! card's colour, hairline grid lines, muted 12 px axis labels, and a hover
//! layer on every chart (a guide and the values under the pointer, in a
//! tooltip on the floating surface).
//!
//! They keep the builders of the charts the app had before HeroGPUI
//! (`AreaChart::new(data).x(…).y(…).stroke(…).fill(…).name(…)`), so a page
//! reads as before. Lines are straight between the points and nothing
//! animates.

use std::panic::Location;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Background, Bounds, ElementId, Entity, Hitbox, HitboxBehavior, Hsla,
    IntoElement, MouseMoveEvent, ParentElement as _, PathBuilder, Pixels, Point, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, TextAlign, TextRun, Window, anchored,
    canvas, deferred, div, fill, point, px, size,
};
use herogpui::theme::ActiveTheme as _;

use crate::StyledExt as _;
use crate::theme;

type Value<T> = Rc<dyn Fn(&T) -> f64>;
type Label<T> = Rc<dyn Fn(&T) -> SharedString>;
type SeriesValue<T> = Rc<dyn Fn(&T, usize, f64) -> SharedString>;
type SliceValue<T> = Rc<dyn Fn(&T) -> f32>;
type SliceColor<T> = Rc<dyn Fn(&T) -> Hsla>;
type SliceText<T> = Rc<dyn Fn(&T, f32, f32) -> SharedString>;

/// The axis labels' size, and the room between them and the plot.
const LABEL_SIZE: f32 = 12.;
const LABEL_GAP: f32 = 8.;

/// What the pointer is over, kept between frames.
#[derive(Clone, Copy, Default, PartialEq)]
struct Hover {
    /// The point (or slice) under the pointer.
    index: Option<usize>,
    /// Where the pointer is, in the window.
    at: Point<Pixels>,
}

/// An id for a chart's hover, from where it is built when it has none.
fn caller_id(location: &Location<'_>) -> ElementId {
    ElementId::Name(
        format!(
            "chart:{}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        )
        .into(),
    )
}

struct Series<T> {
    y: Value<T>,
    stroke: Hsla,
    fill: Option<Background>,
    name: SharedString,
}

/// A chart of values along a run of points: what [`AreaChart`] and
/// [`LineChart`] share.
struct XyChart<T> {
    id: ElementId,
    data: Rc<Vec<T>>,
    area: bool,
    dots: bool,
    x: Option<Label<T>>,
    series: Vec<Series<T>>,
    /// A name given before any series.
    name: SharedString,
    x_tick_count: Option<usize>,
    y_axis: bool,
    y_domain: Option<(f64, f64)>,
    y_padding: (f64, f64),
    y_tick_count: usize,
    y_tick_format: Rc<dyn Fn(f64) -> SharedString>,
    reference: Option<f64>,
    tooltip_title: Option<Label<T>>,
    tooltip_value: Option<SeriesValue<T>>,
    style: StyleRefinement,
}

impl<T: 'static> XyChart<T> {
    fn new(data: Vec<T>, area: bool, location: &Location<'_>) -> Self {
        Self {
            id: caller_id(location),
            data: Rc::new(data),
            area,
            dots: false,
            x: None,
            series: Vec::new(),
            name: SharedString::default(),
            x_tick_count: None,
            y_axis: false,
            y_domain: None,
            y_padding: (0.1, 0.),
            y_tick_count: 5,
            y_tick_format: Rc::new(|value| format!("{value}").into()),
            reference: None,
            tooltip_title: None,
            tooltip_value: None,
            style: StyleRefinement::default(),
        }
    }

    fn last(&mut self) -> Option<&mut Series<T>> {
        self.series.last_mut()
    }

    /// The axis: its bottom and top values.
    fn domain(&self) -> (f64, f64) {
        if let Some(domain) = self.y_domain {
            return domain;
        }
        let max = self
            .data
            .iter()
            .flat_map(|item| self.series.iter().map(move |series| (series.y)(item)))
            .fold(0., f64::max);
        let (top, bottom) = self.y_padding;
        let range = if max > 0. { max } else { 1. };
        (-range * bottom, max + range * top)
    }
}

/// The geometry a chart is painted with, once its bounds are known.
struct Plot {
    bounds: Bounds<Pixels>,
    count: usize,
    domain: (f64, f64),
}

impl Plot {
    fn x(&self, index: usize) -> Pixels {
        if self.count <= 1 {
            return self.bounds.center().x;
        }
        self.bounds.left() + self.bounds.size.width * (index as f32 / (self.count - 1) as f32)
    }

    fn y(&self, value: f64) -> Pixels {
        let (min, max) = self.domain;
        let share = if max > min {
            (value - min) / (max - min)
        } else {
            0.
        };
        self.bounds.bottom() - self.bounds.size.height * share.clamp(0., 1.) as f32
    }

    /// The point nearest to `x`.
    fn index_at(&self, x: Pixels) -> usize {
        if self.count <= 1 {
            return 0;
        }
        let share = ((x - self.bounds.left()) / self.bounds.size.width).clamp(0., 1.);
        (share * (self.count - 1) as f32).round() as usize
    }
}

/// `text` at 12 px in `color`, laid out on one line.
fn shape(text: SharedString, color: Hsla, window: &mut Window) -> gpui::ShapedLine {
    let font = window.text_style().font();
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text, px(LABEL_SIZE), &[run], None)
}

/// The ticks of a value axis: `count` values evenly from its bottom to its
/// top.
fn ticks(domain: (f64, f64), count: usize) -> Vec<f64> {
    let count = count.max(2);
    let (min, max) = domain;
    (0..count)
        .map(|i| min + (max - min) * i as f64 / (count - 1) as f64)
        .collect()
}

/// Which points get a label under the axis: `count` of them, the first and
/// the last always among them.
fn label_indexes(points: usize, count: usize) -> Vec<usize> {
    match (points, count) {
        (0, _) | (_, 0) => Vec::new(),
        (1, _) | (_, 1) => vec![0],
        _ => {
            let count = count.min(points);
            let last = points - 1;
            let mut picked: Vec<usize> = (0..count)
                .map(|i| (i * last + (count - 1) / 2) / (count - 1))
                .collect();
            picked.dedup();
            picked
        }
    }
}

impl<T: 'static> XyChart<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let hover = window.use_keyed_state(self.id.clone(), cx, |_, _| Hover::default());
        let state = *hover.read(cx);
        let colors = &cx.theme().colors;
        let (muted, surface, text) = (colors.muted, colors.surface.background, colors.foreground);
        let grid = theme::palette(cx).chart_grid;
        let tooltip = state.index.and_then(|index| {
            let item = self.data.get(index)?;
            let title = self.tooltip_title.as_ref().map(|title| title(item));
            let rows = self
                .series
                .iter()
                .enumerate()
                .map(|(ix, series)| {
                    let value = (series.y)(item);
                    let shown = match &self.tooltip_value {
                        Some(format) => format(item, ix, value),
                        None => (self.y_tick_format)(value),
                    };
                    let name = if series.name.is_empty() {
                        self.name.clone()
                    } else {
                        series.name.clone()
                    };
                    (series.stroke, name, shown)
                })
                .collect();
            Some(tooltip_card(title, rows, state.at, cx))
        });
        let chart = Rc::new(self);
        let paint_chart = chart.clone();
        let mut root = div().relative().size_full().child(
            canvas(
                move |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox: Hitbox, window, cx| {
                    paint_chart.paint(
                        bounds,
                        &hitbox,
                        &hover,
                        (muted, surface, text, grid),
                        window,
                        cx,
                    );
                },
            )
            .size_full(),
        );
        root.style().refine(&chart.style);
        root.children(tooltip).into_any_element()
    }

    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        hitbox: &Hitbox,
        hover: &Entity<Hover>,
        (muted, surface, _text, grid): (Hsla, Hsla, Hsla, Hsla),
        window: &mut Window,
        cx: &mut App,
    ) {
        let domain = self.domain();
        let tick_values = ticks(domain, self.y_tick_count);
        let tick_labels: Vec<_> = tick_values
            .iter()
            .map(|value| shape((self.y_tick_format)(*value), muted, window))
            .collect();
        let label_width = if self.y_axis {
            tick_labels
                .iter()
                .map(|line| line.width)
                .fold(px(0.), Pixels::max)
                + px(LABEL_GAP)
        } else {
            px(0.)
        };
        let line_height = px(LABEL_SIZE * 1.4);
        let x_labels: Vec<(usize, gpui::ShapedLine)> = match &self.x {
            Some(x) => label_indexes(
                self.data.len(),
                self.x_tick_count.unwrap_or(self.data.len()),
            )
            .into_iter()
            .map(|ix| (ix, shape(x(&self.data[ix]), muted, window)))
            .collect(),
            None => Vec::new(),
        };
        let bottom = if x_labels.is_empty() {
            px(0.)
        } else {
            line_height + px(LABEL_GAP / 2.)
        };
        // Half a label above the top tick, so its label isn't cut; room on
        // the right for half of the last date.
        let right = x_labels
            .last()
            .map(|(_, line)| line.width / 2.)
            .unwrap_or(px(0.))
            .max(px(4.));
        let left = label_width.max(
            x_labels
                .first()
                .map(|(_, line)| line.width / 2.)
                .unwrap_or(px(0.)),
        );
        let plot = Plot {
            bounds: Bounds::from_corners(
                point(bounds.left() + left, bounds.top() + line_height / 2.),
                point(bounds.right() - right, bounds.bottom() - bottom),
            ),
            count: self.data.len(),
            domain,
        };
        if plot.bounds.size.width <= px(0.) || plot.bounds.size.height <= px(0.) {
            return;
        }

        // The grid and the value axis.
        for (value, label) in tick_values.iter().zip(&tick_labels) {
            let y = plot.y(*value);
            window.paint_quad(fill(
                Bounds::new(
                    point(plot.bounds.left(), y),
                    size(plot.bounds.size.width, px(1.)),
                ),
                grid,
            ));
            if self.y_axis {
                let origin = point(bounds.left(), y - line_height / 2.);
                label
                    .paint(
                        origin,
                        line_height,
                        TextAlign::Right,
                        Some(label_width - px(LABEL_GAP)),
                        window,
                        cx,
                    )
                    .ok();
            }
        }
        for (ix, label) in &x_labels {
            let x = (plot.x(*ix) - label.width / 2.)
                .max(bounds.left())
                .min(bounds.right() - label.width);
            label
                .paint(
                    point(x, bounds.bottom() - line_height),
                    line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                )
                .ok();
        }

        // The series, the first underneath.
        for series in &self.series {
            let points: Vec<Point<Pixels>> = self
                .data
                .iter()
                .enumerate()
                .map(|(ix, item)| point(plot.x(ix), plot.y((series.y)(item))))
                .collect();
            if self.area
                && let (Some(fill_color), Some(first), Some(last)) =
                    (series.fill, points.first(), points.last())
            {
                let mut area = PathBuilder::fill();
                area.move_to(point(first.x, plot.bounds.bottom()));
                for at in &points {
                    area.line_to(*at);
                }
                area.line_to(point(last.x, plot.bounds.bottom()));
                area.close();
                if let Ok(path) = area.build() {
                    window.paint_path(path, fill_color);
                }
            }
            if points.len() > 1 {
                let mut line = PathBuilder::stroke(px(2.));
                line.move_to(points[0]);
                for at in &points[1..] {
                    line.line_to(*at);
                }
                if let Ok(path) = line.build() {
                    window.paint_path(path, series.stroke);
                }
            }
            if self.dots || points.len() == 1 {
                for at in &points {
                    dot(*at, series.stroke, surface, window);
                }
            }
        }

        if let Some(value) = self.reference {
            let y = plot.y(value);
            let mut line = PathBuilder::stroke(px(1.5)).dash_array(&[px(4.), px(4.)]);
            line.move_to(point(plot.bounds.left(), y));
            line.line_to(point(plot.bounds.right(), y));
            if let Ok(path) = line.build() {
                window.paint_path(path, muted);
            }
        }

        // The hover layer: a guide down the point under the pointer, each
        // series' dot on it.
        let current = *hover.read(cx);
        if let Some(ix) = current.index.filter(|ix| *ix < self.data.len()) {
            let x = plot.x(ix);
            window.paint_quad(fill(
                Bounds::new(
                    point(x - px(0.5), plot.bounds.top()),
                    size(px(1.), plot.bounds.size.height),
                ),
                muted.opacity(0.5),
            ));
            for series in &self.series {
                let at = point(x, plot.y((series.y)(&self.data[ix])));
                dot(at, series.stroke, surface, window);
            }
        }

        let (hitbox, hover) = (hitbox.clone(), hover.clone());
        let plot_bounds = plot.bounds;
        window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
            let inside = hitbox.is_hovered(window)
                && event.position.x >= plot_bounds.left() - px(8.)
                && event.position.x <= plot_bounds.right() + px(8.);
            let next = Hover {
                index: inside.then(|| plot.index_at(event.position.x)),
                at: event.position,
            };
            let previous = *hover.read(cx);
            if previous.index != next.index || (next.index.is_some() && previous.at != next.at) {
                hover.update(cx, |state, _| *state = next);
                window.refresh();
            }
        });
    }
}

/// An 8 px dot ringed with the card's colour, as the charts mark a value.
fn dot(at: Point<Pixels>, color: Hsla, ring: Hsla, window: &mut Window) {
    let circle = |radius: f32, color: Hsla, window: &mut Window| {
        let r = px(radius);
        window.paint_quad(
            fill(
                Bounds::new(point(at.x - r, at.y - r), size(r * 2., r * 2.)),
                color,
            )
            .corner_radii(r),
        );
    };
    circle(6., ring, window);
    circle(4., color, window);
}

/// The hover's tooltip: a title, then a row per value (its swatch, its name,
/// the value), on the floating surface near the pointer.
fn tooltip_card(
    title: Option<SharedString>,
    rows: Vec<(Hsla, SharedString, SharedString)>,
    at: Point<Pixels>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let (fill_color, text, muted) = (
        colors.overlay.background,
        colors.overlay.foreground,
        colors.muted,
    );
    let card = div()
        .v_flex()
        .gap_1()
        .px_3()
        .py_2()
        .min_w_32()
        .rounded(theme::inner_radius(cx) / 2.)
        .bg(fill_color)
        .text_color(text)
        .text_xs()
        .shadow(theme::overlay_shadow(cx))
        .children(title.map(|title| div().font_weight(gpui::FontWeight::SEMIBOLD).child(title)))
        .children(rows.into_iter().map(|(color, name, value)| {
            div()
                .h_flex()
                .gap_2()
                .child(div().size_2().flex_none().rounded_sm().bg(color))
                .when_named(&name, muted)
                .child(div().font_weight(gpui::FontWeight::MEDIUM).child(value))
        }));
    deferred(
        anchored()
            .position(point(at.x + px(12.), at.y + px(12.)))
            .anchor(Anchor::TopLeft)
            .snap_to_window_with_margin(px(8.))
            .child(card),
    )
    .with_priority(2)
    .into_any_element()
}

/// A tooltip row's name, when its series has one.
trait NamedRow {
    fn when_named(self, name: &SharedString, color: Hsla) -> Self;
}

impl NamedRow for gpui::Div {
    fn when_named(self, name: &SharedString, color: Hsla) -> Self {
        if name.is_empty() {
            self
        } else {
            self.child(div().flex_1().text_color(color).child(name.clone()))
        }
    }
}

/// The builders [`AreaChart`] and [`LineChart`] share.
macro_rules! xy_builders {
    ($chart:ident) => {
        impl<T: 'static> $chart<T> {
            /// Kept for the call sites: the charts never animate.
            pub fn appear(self, _: bool) -> Self {
                self
            }

            /// Kept for the call sites: lines are always straight.
            pub fn linear(self) -> Self {
                self
            }

            /// Tells the hover of this chart apart from another's built at the
            /// same place.
            pub fn id(mut self, id: impl Into<ElementId>) -> Self {
                self.0.id = id.into();
                self
            }

            /// The label under the axis of each point.
            pub fn x(mut self, x: impl Fn(&T) -> SharedString + 'static) -> Self {
                self.0.x = Some(Rc::new(x));
                self
            }

            /// How many points get a label under the axis (every one by
            /// default), the first and the last among them.
            pub fn x_tick_count(mut self, count: usize) -> Self {
                self.0.x_tick_count = Some(count);
                self
            }

            /// A series: its value at each point. `stroke`, `name` (and an
            /// area's `fill`) after it set its look.
            pub fn y(mut self, y: impl Fn(&T) -> f64 + 'static) -> Self {
                self.0.series.push(Series {
                    y: Rc::new(y),
                    stroke: gpui::transparent_black(),
                    fill: None,
                    name: SharedString::default(),
                });
                self
            }

            /// The last series' line colour.
            pub fn stroke(mut self, stroke: impl Into<Hsla>) -> Self {
                if let Some(series) = self.0.last() {
                    series.stroke = stroke.into();
                }
                self
            }

            /// The last series' name, in the tooltip (the chart's when no
            /// series is added yet).
            pub fn name(mut self, name: impl Into<SharedString>) -> Self {
                let name = name.into();
                match self.0.last() {
                    Some(series) => series.name = name,
                    None => self.0.name = name,
                }
                self
            }

            /// Labels the value axis on the left.
            pub fn y_axis(mut self, shown: bool) -> Self {
                self.0.y_axis = shown;
                self
            }

            /// The value axis from `min` to `max` (from zero to the largest
            /// value, with some headroom, by default).
            pub fn y_domain(mut self, min: f64, max: f64) -> Self {
                self.0.y_domain = Some((min, max));
                self
            }

            /// The headroom above and below the values, as shares of their
            /// range, when the axis isn't set.
            pub fn y_padding(mut self, top: f32, bottom: f32) -> Self {
                self.0.y_padding = (f64::from(top), f64::from(bottom));
                self
            }

            /// How many ticks the value axis has, from its bottom to its top.
            pub fn y_tick_count(mut self, count: usize) -> Self {
                self.0.y_tick_count = count;
                self
            }

            /// How a tick's value is written.
            pub fn y_tick_format<S: Into<SharedString>>(
                mut self,
                format: impl Fn(f64) -> S + 'static,
            ) -> Self {
                self.0.y_tick_format = Rc::new(move |value| format(value).into());
                self
            }

            /// A dashed line across at `value` (an average).
            pub fn reference_line(mut self, value: f64) -> Self {
                self.0.reference = Some(value);
                self
            }

            /// The tooltip's title for a point.
            pub fn tooltip_title(mut self, title: impl Fn(&T) -> SharedString + 'static) -> Self {
                self.0.tooltip_title = Some(Rc::new(title));
                self
            }
        }

        impl<T: 'static> Styled for $chart<T> {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.0.style
            }
        }

        impl<T: 'static> RenderOnce for $chart<T> {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(window, cx)
            }
        }
    };
}

/// Overlaid areas, one per series, each with its line on top (the first
/// series underneath).
#[derive(IntoElement)]
#[must_use = "a chart draws only once it is a child of an element"]
pub struct AreaChart<T: 'static>(XyChart<T>);

impl<T: 'static> AreaChart<T> {
    /// A chart of `data`'s points, in order.
    #[track_caller]
    pub fn new(data: impl IntoIterator<Item = T>) -> Self {
        Self(XyChart::new(
            data.into_iter().collect(),
            true,
            Location::caller(),
        ))
    }

    /// The last series' fill under its line.
    pub fn fill(mut self, fill: impl Into<Background>) -> Self {
        if let Some(series) = self.0.last() {
            series.fill = Some(fill.into());
        }
        self
    }

    /// How a value is written in the tooltip, given its point, its series'
    /// index (in the order `y` added them) and the value.
    pub fn tooltip_value(
        mut self,
        value: impl Fn(&T, usize, f64) -> SharedString + 'static,
    ) -> Self {
        self.0.tooltip_value = Some(Rc::new(value));
        self
    }
}

xy_builders!(AreaChart);

/// Lines, one per series.
#[derive(IntoElement)]
#[must_use = "a chart draws only once it is a child of an element"]
pub struct LineChart<T: 'static>(XyChart<T>);

impl<T: 'static> LineChart<T> {
    /// A chart of `data`'s points, in order.
    #[track_caller]
    pub fn new(data: impl IntoIterator<Item = T>) -> Self {
        Self(XyChart::new(
            data.into_iter().collect(),
            false,
            Location::caller(),
        ))
    }

    /// Marks every point with a dot.
    pub fn dot(mut self) -> Self {
        self.0.dots = true;
        self
    }

    /// How a value is written in the tooltip, given its point and the value.
    pub fn tooltip_value(mut self, value: impl Fn(&T, f64) -> SharedString + 'static) -> Self {
        self.0.tooltip_value = Some(Rc::new(move |item, _, v| value(item, v)));
        self
    }
}

xy_builders!(LineChart);

/// A donut: the slices round a ring, clockwise from the top, a little apart.
#[derive(IntoElement)]
#[must_use = "a chart draws only once it is a child of an element"]
pub struct PieChart<T: 'static> {
    id: ElementId,
    data: Rc<Vec<T>>,
    inner_ratio: f32,
    pad_angle: f32,
    value: Option<SliceValue<T>>,
    color: Option<SliceColor<T>>,
    tooltip_name: Option<Label<T>>,
    tooltip_value: Option<SliceText<T>>,
    style: StyleRefinement,
}

impl<T: 'static> PieChart<T> {
    /// A donut of `data`'s slices, in order.
    #[track_caller]
    pub fn new(data: impl IntoIterator<Item = T>) -> Self {
        Self {
            id: caller_id(Location::caller()),
            data: Rc::new(data.into_iter().collect()),
            inner_ratio: 0.,
            pad_angle: 0.,
            value: None,
            color: None,
            tooltip_name: None,
            tooltip_value: None,
            style: StyleRefinement::default(),
        }
    }

    /// Tells this donut's hover apart from another's.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Kept for the call sites: the charts never animate.
    pub fn appear(self, _: bool) -> Self {
        self
    }

    /// The hole's radius, as a share of the ring's.
    pub fn inner_radius_ratio(mut self, ratio: f32) -> Self {
        self.inner_ratio = ratio;
        self
    }

    /// The gap between two slices, in radians.
    pub fn pad_angle(mut self, angle: f32) -> Self {
        self.pad_angle = angle;
        self
    }

    /// A slice's size.
    pub fn value(mut self, value: impl Fn(&T) -> f32 + 'static) -> Self {
        self.value = Some(Rc::new(value));
        self
    }

    /// A slice's colour.
    pub fn color<H: Into<Hsla>>(mut self, color: impl Fn(&T) -> H + 'static) -> Self {
        self.color = Some(Rc::new(move |item| color(item).into()));
        self
    }

    /// A slice's name in the tooltip.
    pub fn tooltip_name(mut self, name: impl Fn(&T) -> SharedString + 'static) -> Self {
        self.tooltip_name = Some(Rc::new(name));
        self
    }

    /// How a slice's value is written in the tooltip, given the slice, its
    /// value and its share of the whole (in percent).
    pub fn tooltip_value(mut self, value: impl Fn(&T, f32, f32) -> SharedString + 'static) -> Self {
        self.tooltip_value = Some(Rc::new(value));
        self
    }

    /// The slices' angles, clockwise from the top: (start, end) in radians.
    fn angles(&self) -> Vec<(f32, f32)> {
        let values: Vec<f32> = self
            .data
            .iter()
            .map(|item| self.value.as_ref().map_or(0., |value| value(item)).max(0.))
            .collect();
        let total: f32 = values.iter().sum();
        let mut start = 0.;
        values
            .iter()
            .map(|value| {
                let sweep = if total > 0. {
                    value / total * std::f32::consts::TAU
                } else {
                    0.
                };
                let slice = (start, start + sweep);
                start += sweep;
                slice
            })
            .collect()
    }
}

impl<T: 'static> Styled for PieChart<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The point at `angle` (clockwise from the top) on a circle.
fn on_circle(center: Point<Pixels>, radius: Pixels, angle: f32) -> Point<Pixels> {
    point(
        center.x + radius * angle.sin(),
        center.y - radius * angle.cos(),
    )
}

impl<T: 'static> RenderOnce for PieChart<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hover = window.use_keyed_state(self.id.clone(), cx, |_, _| Hover::default());
        let state = *hover.read(cx);
        let total: f32 = self
            .data
            .iter()
            .map(|item| self.value.as_ref().map_or(0., |value| value(item)).max(0.))
            .sum();
        let tooltip = state.index.and_then(|ix| {
            let item = self.data.get(ix)?;
            let value = self.value.as_ref().map_or(0., |value| value(item));
            let share = if total > 0. { value / total * 100. } else { 0. };
            let name = self
                .tooltip_name
                .as_ref()
                .map(|name| name(item))
                .unwrap_or_default();
            let shown = match &self.tooltip_value {
                Some(format) => format(item, value, share),
                None => format!("{value}").into(),
            };
            let color = self
                .color
                .as_ref()
                .map_or(cx.theme().colors.muted, |color| color(item));
            Some(tooltip_card(None, vec![(color, name, shown)], state.at, cx))
        });
        let surface = cx.theme().colors.surface.background;
        let mut root = div().relative().size_full();
        root.style().refine(&self.style);
        let chart = Rc::new(self);
        root.child(
            canvas(
                move |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox: Hitbox, window, cx| {
                    let angles = chart.angles();
                    let center = bounds.center();
                    let outer = bounds.size.width.min(bounds.size.height) * 0.4;
                    let inner = outer * chart.inner_ratio;
                    let current = hover.read(cx).index;
                    for (ix, (start, end)) in angles.iter().enumerate() {
                        let pad = (chart.pad_angle / 2.).min((end - start) / 2.);
                        let (start, end) = (start + pad, end - pad);
                        if end <= start {
                            continue;
                        }
                        let grow = if current == Some(ix) { px(4.) } else { px(0.) };
                        let steps = (((end - start) / 0.03).ceil() as usize).max(2);
                        let mut slice = PathBuilder::fill();
                        for step in 0..=steps {
                            let angle = start + (end - start) * step as f32 / steps as f32;
                            let at = on_circle(center, outer + grow, angle);
                            if step == 0 {
                                slice.move_to(at);
                            } else {
                                slice.line_to(at);
                            }
                        }
                        for step in (0..=steps).rev() {
                            let angle = start + (end - start) * step as f32 / steps as f32;
                            slice.line_to(on_circle(center, inner, angle));
                        }
                        slice.close();
                        let item = &chart.data[ix];
                        let color = chart.color.as_ref().map_or(surface, |color| color(item));
                        if let Ok(path) = slice.build() {
                            window.paint_path(path, color);
                        }
                    }
                    window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                        let offset = event.position - center;
                        let (dx, dy) = (f32::from(offset.x), f32::from(offset.y));
                        let distance = (dx * dx + dy * dy).sqrt();
                        let over = hitbox.is_hovered(window)
                            && distance >= f32::from(inner)
                            && distance <= f32::from(outer + px(4.));
                        let index = over.then(|| {
                            let angle = f32::from(offset.x)
                                .atan2(-f32::from(offset.y))
                                .rem_euclid(std::f32::consts::TAU);
                            angles
                                .iter()
                                .position(|(start, end)| angle >= *start && angle < *end)
                        });
                        let next = Hover {
                            index: index.flatten(),
                            at: event.position,
                        };
                        let previous = *hover.read(cx);
                        if previous.index != next.index
                            || (next.index.is_some() && previous.at != next.at)
                        {
                            hover.update(cx, |state, _| *state = next);
                            window.refresh();
                        }
                    });
                },
            )
            .size_full(),
        )
        .children(tooltip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_spread_with_the_ends_in() {
        assert_eq!(label_indexes(10, 3), [0, 5, 9]);
        assert_eq!(label_indexes(2, 3), [0, 1]);
        assert_eq!(label_indexes(1, 3), [0]);
        assert!(label_indexes(0, 3).is_empty());
    }

    #[test]
    fn ticks_run_from_the_bottom_to_the_top() {
        assert_eq!(ticks((0., 90.), 4), [0., 30., 60., 90.]);
    }
}
