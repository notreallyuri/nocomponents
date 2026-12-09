//! A value chosen by dragging along a track.
//!
//! The value is a `Vec<f64>` and a range slider is the two-element case, so the geometry, the
//! keyboard contract and the ARIA are written once. Thumbs clamp to their neighbours.
//!
//! Dragging goes through [`crate::primitives::drag`], so a pointer that leaves the track mid-drag
//! still belongs to the drag. Positions are geometry, so this layer writes the inline
//! `left`/`width` — or `right`, `bottom` or `top` when the track runs the other way.
//!
//! A horizontal track runs left to right and a vertical one bottom to top. `inverted` flips the
//! axis it is on, so a vertical page scrubber can start at the top and a right-to-left track can
//! start at the right: the pointer, the thumbs, the range and the arrow keys along the axis all
//! follow, while `aria-valuemin`, `aria-valuemax` and `aria-valuenow` stay the values themselves.
//! `data-inverted="true"` is written wherever `data-orientation` is, for styling to target.
//!
//! A slider takes part in a native form through `<input type="hidden">`s, one per thumb: a lone
//! thumb is submitted under `name`, and a range under `name[]` once per thumb, lowest first — the
//! convention Radix uses and the one a server reading repeated fields expects.

use crate::{
    primitives::{
        drag::{DragPoint, use_drag},
        field::FieldControl,
    },
    utils::{
        controllable::controllable,
        form::{non_empty, on_form_reset},
        types::Orientation,
    },
};
use leptos::{context::Provider, ev, prelude::*, wasm_bindgen::JsCast};
use leptos_node_ref::AnyNodeRef;
use nocomponents_core::slider::{
    clamp_and_step, fraction_to_value, key_direction, nearest_thumb, pointer_fraction, range_style,
    thumb_style, value_to_percent,
};
use web_sys::{Element, HtmlElement};

#[derive(Copy, Clone)]
pub struct SliderContext {
    pub values: RwSignal<Vec<f64>>,
    pub min: Signal<f64>,
    pub max: Signal<f64>,
    pub step: Signal<f64>,
    pub orientation: Orientation,
    /// Whether the track runs from its other end: right to left, or top to bottom.
    pub inverted: Signal<bool>,
    pub disabled: Signal<bool>,
    /// What the surrounding [`crate::primitives::field`] hands a control: the id the label points
    /// at, which the first thumb wears, and the description and invalid state every thumb wears.
    pub field: FieldControl,
    /// The thumb currently being dragged, so the styled layer can mark it.
    pub active_thumb: RwSignal<Option<usize>>,
    pub track_ref: AnyNodeRef,
}

impl SliderContext {
    /// Whether the track is vertical.
    pub fn vertical(&self) -> bool {
        self.orientation == Orientation::Vertical
    }

    /// `data-inverted` for any part: `"true"` when inverted, and absent otherwise.
    pub fn data_inverted(&self) -> Option<&'static str> {
        self.inverted.get().then_some("true")
    }

    /// Where a value sits along the track, 0.0 at `min` and 1.0 at `max`.
    pub fn percent(&self, value: f64) -> f64 {
        value_to_percent(value, self.min.get(), self.max.get())
    }

    fn snap(&self, value: f64) -> f64 {
        clamp_and_step(value, self.min.get(), self.max.get(), self.step.get())
    }

    /// The bounds a thumb may move between: the track ends, or its neighbours.
    pub fn bounds(&self, index: usize) -> (f64, f64) {
        self.values.with(|values| {
            let lower = if index == 0 {
                self.min.get()
            } else {
                values[index - 1]
            };
            let upper = if index + 1 >= values.len() {
                self.max.get()
            } else {
                values[index + 1]
            };
            (lower, upper)
        })
    }

    pub fn value_at(&self, index: usize) -> f64 {
        self.values
            .with(|values| values.get(index).copied().unwrap_or(self.min.get()))
    }

    pub fn set_thumb(&self, index: usize, value: f64) {
        let (lower, upper) = self.bounds(index);
        let next = self.snap(value).clamp(lower, upper);

        self.values.update(|values| {
            if let Some(slot) = values.get_mut(index)
                && *slot != next
            {
                *slot = next;
            }
        });
    }

    /// Nudge a thumb by whole steps, for the keyboard.
    pub fn step_thumb(&self, index: usize, steps: f64) {
        let step = self.step.get();
        let step = if step > 0.0 { step } else { 1.0 };
        self.set_thumb(index, self.value_at(index) + steps * step);
    }

    /// The value under a pointer, from the track's own box.
    pub fn value_from_pointer(&self, client_x: f64, client_y: f64) -> Option<f64> {
        let track = self.track_ref.get_untracked()?;
        let rect = track.dyn_ref::<Element>()?.get_bounding_client_rect();

        let vertical = self.vertical();
        let fraction = if vertical {
            pointer_fraction(
                client_y,
                rect.top(),
                rect.height(),
                true,
                self.inverted.get_untracked(),
            )
        } else {
            pointer_fraction(
                client_x,
                rect.left(),
                rect.width(),
                false,
                self.inverted.get_untracked(),
            )
        }?;

        Some(fraction_to_value(fraction, self.min.get(), self.max.get()))
    }

    /// The thumb a press on the track picks up. Ties go to the lower thumb, except at the top of
    /// the range, where it has nowhere to go.
    pub fn closest_thumb(&self, value: f64) -> usize {
        self.values.with(|values| nearest_thumb(values, value))
    }
}

pub fn use_slider() -> SliderContext {
    expect_context::<SliderContext>()
}

#[component]
pub fn SliderRoot(
    #[prop(into, default = 0.0.into())] min: Signal<f64>,
    #[prop(into, default = 100.0.into())] max: Signal<f64>,
    #[prop(into, default = 1.0.into())] step: Signal<f64>,
    #[prop(optional)] orientation: Orientation,
    /// Runs the track from its other end: a horizontal one from the right, a vertical one from
    /// the top. The pointer, the thumbs, the range and the arrow keys along the axis follow.
    #[prop(optional, into)]
    inverted: Signal<bool>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] class: Signal<String>,
    /// The id of the first thumb, which a `FieldLabel` points at. Inside a field one is minted.
    #[prop(optional, into)]
    id: Signal<String>,
    /// The name the values are submitted under. Empty leaves them out of a form's data.
    #[prop(optional, into)]
    name: Signal<String>,
    /// The `id` of a `<form>` the slider belongs to when it is not inside one. Empty means the
    /// one around it.
    #[prop(optional, into)]
    form: Signal<String>,
    /// Omit for an uncontrolled slider. The length decides how many thumbs there are.
    #[prop(default = None, into)]
    value: Option<RwSignal<Vec<f64>>>,
    /// The values an uncontrolled slider starts with; one `min` thumb when omitted. Ignored when
    /// `value` is given.
    #[prop(optional)]
    default_value: Option<Vec<f64>>,
    /// Called with the new values whenever a thumb moves, however that came about.
    #[prop(optional, into)]
    on_value_change: Option<Callback<Vec<f64>>>,
    children: Children,
) -> impl IntoView {
    let default_value = default_value.unwrap_or_else(|| vec![min.get_untracked()]);
    let values = controllable(value, default_value, on_value_change);
    let initial = values.get_untracked();
    let field = FieldControl::new(id, disabled);
    let disabled = field.disabled;
    let root_ref = AnyNodeRef::new();
    on_form_reset(root_ref, move || values.set(initial.clone()));
    let count = Memo::new(move |_| values.with(|values| values.len()));

    let context = SliderContext {
        values,
        min,
        max,
        step,
        orientation,
        inverted,
        disabled,
        field,
        active_thumb: RwSignal::new(None),
        track_ref: AnyNodeRef::new(),
    };

    // Which thumb the press picked up, for the rest of the gesture.
    let thumb = StoredValue::new(0usize);

    let drag = use_drag(move |point: DragPoint| {
        if let Some(value) = context.value_from_pointer(point.client_x, point.client_y) {
            context.set_thumb(thumb.get_value(), value);
        }
    })
    // The nearest thumb moves to the press and is picked up from there, so a click and a drag
    // are one gesture.
    .on_start(move |point: DragPoint| {
        let Some(value) = context.value_from_pointer(point.client_x, point.client_y) else {
            return;
        };

        let index = context.closest_thumb(value);
        thumb.set_value(index);
        context.active_thumb.set(Some(index));
        context.set_thumb(index, value);
        focus_thumb(context.track_ref, index);
    })
    .on_end(move |_| context.active_thumb.set(None));

    let start_drag = move |e: ev::PointerEvent| {
        if !disabled.get_untracked() {
            drag.start(&e);
        }
    };

    let orientation_str = orientation.as_str();

    view! {
        <Provider value=context>
            <div
                node_ref=root_ref
                data-slot="slider"
                data-orientation=orientation_str
                data-inverted=move || context.data_inverted()
                data-disabled=move || disabled.get().then_some("true")
                on:pointerdown=start_drag
                class=class
            >
                {children()}
                {move || {
                    (0..count.get())
                        .map(|index| {
                            view! {
                                <input
                                    type="hidden"
                                    name=move || {
                                        non_empty(name)
                                            .map(|name| {
                                                if count.get() > 1 { format!("{name}[]") } else { name }
                                            })
                                    }
                                    form=move || non_empty(form)
                                    value=move || context.value_at(index).to_string()
                                    disabled=move || disabled.get()
                                />
                            }
                        })
                        .collect_view()
                }}
            </div>
        </Provider>
    }
}

/// Moves focus onto the thumb being dragged, so a release leaves the keyboard on it.
fn focus_thumb(track_ref: AnyNodeRef, index: usize) {
    if let Some(track) = track_ref.get_untracked()
        && let Some(root) = track
            .dyn_ref::<Element>()
            .and_then(|e| e.closest("[data-slot=slider]").ok().flatten())
        && let Ok(thumbs) = root.query_selector_all("[data-slot=slider-thumb]")
        && let Some(thumb) = thumbs.item(index as u32)
        && let Ok(thumb) = thumb.dyn_into::<HtmlElement>()
    {
        let _ = thumb.focus();
    }
}

#[component]
pub fn SliderTrackRoot(
    #[prop(optional, into)] class: Signal<String>,
    children: Children,
) -> impl IntoView {
    let ctx = use_slider();

    view! {
        <div
            node_ref=ctx.track_ref
            data-slot="slider-track"
            data-orientation=ctx.orientation.as_str()
            data-inverted=move || ctx.data_inverted()
            class=class
        >
            {children()}
        </div>
    }
}

/// The filled stretch of track: from the start to the only thumb, or between the outer two.
#[component]
pub fn SliderRangeRoot(#[prop(optional, into)] class: Signal<String>) -> impl IntoView {
    let ctx = use_slider();

    let span = move || {
        let (from, to) = ctx.values.with(|values| {
            let lowest = values.iter().copied().fold(f64::MAX, f64::min);
            let highest = values.iter().copied().fold(f64::MIN, f64::max);
            if values.len() > 1 {
                (lowest, highest)
            } else {
                (ctx.min.get(), highest)
            }
        });

        let start = ctx.percent(from) * 100.0;
        let length = (ctx.percent(to) * 100.0 - start).max(0.0);

        range_style(start, length, ctx.vertical(), ctx.inverted.get())
    };

    view! {
        <div
            data-slot="slider-range"
            data-orientation=ctx.orientation.as_str()
            data-inverted=move || ctx.data_inverted()
            style=span
            class=class
        ></div>
    }
}

#[component]
pub fn SliderThumbRoot(
    /// Which value this thumb owns.
    #[prop(default = 0)]
    index: usize,
    #[prop(optional, into)] class: Signal<String>,
    /// What the thumb is called. Empty leaves it to the surrounding `Field`'s label, which the
    /// thumb points `aria-labelledby` at — a `<label for>` cannot name a `<span role="slider">`.
    #[prop(optional, into)]
    aria_label: Signal<String>,
) -> impl IntoView {
    let ctx = use_slider();

    let position = move || {
        let percent = ctx.percent(ctx.value_at(index)) * 100.0;
        thumb_style(percent, ctx.vertical(), ctx.inverted.get())
    };

    let on_keydown = move |e: ev::KeyboardEvent| {
        if ctx.disabled.get_untracked() {
            return;
        }

        let key = e.key();
        if let Some(direction) = key_direction(&key, ctx.vertical(), ctx.inverted.get_untracked()) {
            ctx.step_thumb(index, direction);
            e.prevent_default();
            return;
        }

        let handled = match key.as_str() {
            "PageUp" => {
                ctx.step_thumb(index, 10.0);
                true
            }
            "PageDown" => {
                ctx.step_thumb(index, -10.0);
                true
            }
            "Home" => {
                ctx.set_thumb(index, ctx.min.get());
                true
            }
            "End" => {
                ctx.set_thumb(index, ctx.max.get());
                true
            }
            _ => false,
        };

        if handled {
            e.prevent_default();
        }
    };

    view! {
        <span
            role="slider"
            id=move || if index == 0 { ctx.field.id.get() } else { None }
            aria-label=move || non_empty(aria_label)
            aria-labelledby=move || {
                if aria_label.with(|label| label.is_empty()) {
                    ctx.field.labelled_by.get()
                } else {
                    None
                }
            }
            aria-describedby=move || ctx.field.described_by.get()
            aria-invalid=move || ctx.field.invalid.get().then_some("true")
            data-slot="slider-thumb"
            data-orientation=ctx.orientation.as_str()
            data-inverted=move || ctx.data_inverted()
            data-disabled=move || ctx.disabled.get().then_some("true")
            data-state=move || {
                if ctx.active_thumb.get() == Some(index) { "dragging" } else { "idle" }
            }
            tabindex=move || if ctx.disabled.get() { "-1" } else { "0" }
            aria-orientation=ctx.orientation.as_str()
            // The thumb's own bounds, not the track's: it cannot pass its neighbour.
            aria-valuemin=move || ctx.bounds(index).0
            aria-valuemax=move || ctx.bounds(index).1
            aria-valuenow=move || ctx.value_at(index)
            aria-disabled=move || ctx.disabled.get().then_some("true")
            on:keydown=on_keydown
            style=position
            class=class
        ></span>
    }
}
