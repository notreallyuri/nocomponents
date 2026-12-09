//! A combobox: a button that opens a searchable list and comes back with one value.
//!
//! There is no new state machine here, and that is the point — it is
//! [`crate::primitives::command`] hosted inside a [`crate::primitives::floating`] layer. The
//! floating context owns the chosen `value`, the command context owns the search and the
//! highlight, and the only piece of behaviour this file adds is the bridge between them: choosing
//! an item writes the value and closes the layer.
//!
//! Everything the list is made of — the input, the groups, the empty state — is the command
//! palette's, and is used directly.
//!
//! One value is the default. `multiple` (or passing `values`) turns the root into a multi-select:
//! the chosen values are a `Vec<String>` kept in a [`ComboboxSelection`], an item toggles its own
//! membership, the layer stays open unless `close_on_select` says otherwise, and the listbox is
//! marked `aria-multiselectable`. An item that is given `selected` still owns its own state, which
//! is how a caller builds a selection model of their own, and `indeterminate` adds the third
//! state a tri-state list needs. Every item says where it stands through
//! [`ComboboxItemIndicatorRoot`], as `data-state="checked" | "unchecked" | "indeterminate"`.

use crate::{
    primitives::{
        command::{CommandItemRoot, CommandRoot},
        field::field_control_for_trigger,
        floating::{
            ArrowOpen, FloatingContext, FloatingPortal, FloatingRoot, FloatingTrigger, TriggerAria,
            TriggerRender, floating_options, side_placement,
        },
    },
    utils::{
        controllable::{controllable, forward},
        form::non_empty,
        types::{Align, Side, SideOffset},
    },
};
use floating_ui_leptos::{Placement, UseFloatingReturn, use_floating};
use leptos::{context::Provider, either::Either, prelude::*, wasm_bindgen::JsCast};
use leptos_node_ref::AnyNodeRef;
use web_sys::{FocusOptions, HtmlElement};

pub type ComboboxContext = FloatingContext;

pub fn use_combobox() -> ComboboxContext {
    expect_context::<ComboboxContext>()
}

/// How many animation frames the search box is given to take focus after the list is up: about a
/// quarter of a second at 60 Hz, which is longer than floating-ui and the shell's visibility lift
/// have ever taken, on any engine, to settle.
const FOCUS_FRAMES: u32 = 15;

/// What a combobox holds beyond the single `value` of its [`ComboboxContext`], provided by
/// [`ComboboxRoot`].
#[derive(Copy, Clone)]
pub struct ComboboxSelection {
    /// Whether several items can be chosen at once.
    pub multiple: bool,
    /// The chosen values of a multi-select, in the order they were chosen. Unused otherwise.
    pub values: RwSignal<Vec<String>>,
    /// Whether choosing an item closes the layer when the item does not say: `true` for a single
    /// choice, `false` for a multi-select unless the root was told otherwise.
    pub close_on_select: Signal<bool>,
}

pub fn use_combobox_selection() -> ComboboxSelection {
    expect_context::<ComboboxSelection>()
}

/// Where an item stands, written by [`ComboboxItemIndicatorRoot`] as `data-state`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum ComboboxItemState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

impl ComboboxItemState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unchecked => "unchecked",
            Self::Checked => "checked",
            Self::Indeterminate => "indeterminate",
        }
    }
}

/// Provided by [`ComboboxItemRoot`] to what is inside it.
#[derive(Copy, Clone)]
pub struct ComboboxItemContext {
    pub state: Signal<ComboboxItemState>,
}

pub fn use_combobox_item() -> ComboboxItemContext {
    expect_context::<ComboboxItemContext>()
}

/// Puts focus in the list's search box and checks that it landed, trying again on each frame.
///
/// A `focus()` on an element that is not yet rendered visible does nothing and says nothing, and
/// when that is differs by engine: the shell is `visibility: hidden` until floating-ui has
/// measured it, the style that lifts it is applied by another effect, and WebKitGTK in particular
/// gets there a frame or two after Blink. So the answer is read back from `document.activeElement`
/// rather than assumed.
///
/// It gives up when the list closes, when focus is already somewhere inside it — the user got
/// there first, and moving them would be the bug — and after [`FOCUS_FRAMES`]. The input is looked
/// up on every attempt, so one that mounts after the content is found as well.
fn settle_focus(ctx: ComboboxContext, frame: u32) {
    request_animation_frame(move || {
        if ctx.is_open.try_get_untracked() != Some(true) {
            return;
        }

        let landed = ctx
            .content_ref
            .try_get_untracked()
            .flatten()
            .and_then(|content| {
                let active = document().active_element();
                if content.contains(active.as_deref()) {
                    return Some(true);
                }

                let input = content
                    .query_selector("input")
                    .ok()
                    .flatten()?
                    .dyn_into::<HtmlElement>()
                    .ok()?;
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = input.focus_with_options(&options);

                Some(input.is_same_node(document().active_element().as_deref()))
            })
            .unwrap_or(false);

        if !landed && frame < FOCUS_FRAMES {
            settle_focus(ctx, frame + 1);
        }
    });
}

#[component]
pub fn ComboboxRoot(
    /// The chosen value, held by the caller. Omit it and the root keeps its own.
    #[prop(default = None, into)]
    value: Option<RwSignal<Option<String>>>,
    /// The value the root starts with. Ignored when `value` is given. Declared `optional, into`
    /// rather than `default = None, into` so that `default_value="apple"` compiles: `&str` does
    /// not convert into `Option<String>`.
    #[prop(optional, into)]
    default_value: Option<String>,
    /// Called with the new value whenever the choice changes, however that came about.
    #[prop(optional, into)]
    on_value_change: Option<Callback<Option<String>>>,

    /// What the trigger shows for that value, when the two differ. An item sets it as it is
    /// chosen; preset it alongside `value` for a selection that arrives from outside, since the
    /// items that know the labels do not exist until the list first opens.
    #[prop(optional, into)]
    display_value: RwSignal<Option<String>>,
    #[prop(optional, into)] class: Signal<String>,
    /// The name the chosen value is submitted under, through a hidden input. Empty leaves it out
    /// of a form's data. There is no `required`: a hidden input is exempt from validation, and
    /// the trigger is a button.
    #[prop(optional, into)]
    name: Signal<String>,
    /// The `id` of a `<form>` the combobox belongs to when it is not inside one. Empty means the
    /// one around it.
    #[prop(optional, into)]
    form: Signal<String>,
    /// Whether the list is open, held by the caller. Omit it and the root keeps its own.
    #[prop(default = None, into)]
    open: Option<RwSignal<bool>>,
    /// Whether the list starts open. Ignored when `open` is given.
    #[prop(optional)]
    default_open: bool,
    /// Called with the new value whenever the list opens or closes, however that came about.
    #[prop(optional, into)]
    on_open_change: Option<Callback<bool>>,
    /// Lets several items be chosen at once. Implied by `values`. The chosen values are then
    /// `values`, not `value`, and the hidden input is one per value under the same `name`.
    #[prop(optional)]
    multiple: bool,
    /// The chosen values of a multi-select, held by the caller. Omit it and the root keeps its own.
    #[prop(default = None, into)]
    values: Option<RwSignal<Vec<String>>>,
    /// The values a multi-select starts with. Ignored when `values` is given.
    #[prop(optional, into)]
    default_values: Vec<String>,
    /// Called with the new list whenever the chosen values change, however that came about.
    #[prop(optional, into)]
    on_values_change: Option<Callback<Vec<String>>>,
    /// Whether choosing an item closes the layer, for every item that does not say. Unset, a single
    /// choice closes it and a multi-select keeps it open.
    #[prop(optional, into)]
    close_on_select: MaybeProp<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let multiple = multiple || values.is_some();
    let ctx = FloatingContext {
        value: controllable(value, default_value, on_value_change),
        display_value,
        ..Default::default()
    };
    let selection = ComboboxSelection {
        multiple,
        values: controllable(values, default_values, on_values_change),
        close_on_select: Signal::derive(move || close_on_select.get().unwrap_or(!multiple)),
    };

    view! {
        <Provider value=selection>
            <FloatingRoot
                class=class
                context=ctx
                open=open
                default_open=default_open
                on_open_change=forward(on_open_change)
                trigger_aria=TriggerAria::Popup("listbox")
                arrow_open=ArrowOpen::Open
            >
                {children()}
                {if multiple {
                    Either::Left(
                        view! {
                            <For
                                each=move || selection.values.get()
                                key=|value| value.clone()
                                children=move |value| {
                                    view! {
                                        <input
                                            type="hidden"
                                            name=move || non_empty(name)
                                            form=move || non_empty(form)
                                            value=value
                                        />
                                    }
                                }
                            />
                        },
                    )
                } else {
                    Either::Right(
                        view! {
                            <input
                                type="hidden"
                                name=move || non_empty(name)
                                form=move || non_empty(form)
                                value=move || ctx.value.get().unwrap_or_default()
                            />
                        },
                    )
                }}
            </FloatingRoot>
        </Provider>
    }
}

#[component]
pub fn ComboboxTriggerRoot(
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(default = None, into)] as_child: Option<Callback<TriggerRender, AnyView>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = use_combobox();
    // The same wiring a select's trigger gets: in a field, the label names this trigger rather
    // than an id nothing wears.
    let field = field_control_for_trigger(ctx.trigger_id, ctx.trigger_ref, disabled);

    view! {
        <FloatingTrigger
            context=ctx
            class=class
            disabled=field.disabled
            data_slot="combobox-trigger"
            render=as_child
        >
            {match children {
                Some(children) => Either::Left(children()),
                None => Either::Right(""),
            }}
        </FloatingTrigger>
    }
}

#[component]
pub fn ComboboxPortalRoot(
    /// Mount the layer in this element instead of `<body>` — a sticky or fixed ancestor it should
    /// move with. The fullscreen element still wins when the container is not inside it.
    #[prop(default = None)]
    container: Option<AnyNodeRef>,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = use_combobox();
    let children = StoredValue::new(children);

    view! {
        <FloatingPortal container=container>
            <Show when=move || {
                ctx.is_mounted.get()
            }>{children.with_value(|children| children())}</Show>
        </FloatingPortal>
    }
}

#[component]
pub fn ComboboxContentRoot(
    #[prop(optional, into)] side: Signal<Side>,
    #[prop(optional, into)] align: Signal<Align>,
    #[prop(optional, into)] side_offset: Signal<SideOffset>,
    /// Off when the list arrives already narrowed; forwarded to the command root.
    #[prop(into, default = true.into())]
    should_filter: Signal<bool>,
    /// Whether the search box takes focus when the list opens. Turn it off for a list that should
    /// leave focus where it was, as a touch keyboard that must not pop up does.
    #[prop(into, default = true.into())]
    auto_focus: Signal<bool>,
    #[prop(optional, into)] class: Signal<String>,
    children: Children,
) -> impl IntoView {
    let ctx = use_combobox();
    let selection = use_combobox_selection();
    let floating_ref = ctx.content_ref;

    let UseFloatingReturn {
        floating_styles,
        is_positioned,
        placement,
        ..
    } = use_floating(
        ctx.trigger_ref,
        floating_ref,
        floating_options(side_placement(side, align), side_offset),
    );

    // The search box takes focus as soon as the list is up: a combobox that opens and leaves the
    // caret behind is a listbox with extra steps. `settle_focus` keeps at it until it lands.
    Effect::new(move |was_ready: Option<bool>| {
        let ready = ctx.is_open.get() && is_positioned.get() && auto_focus.get();

        if ready && was_ready != Some(true) {
            settle_focus(ctx, 0);
        }

        ready
    });

    // `aria-multiselectable` belongs to the listbox, which is the command list inside and not
    // something this part renders, so it is written onto the node once the content is mounted.
    Effect::new(move |_| {
        let Some(content) = floating_ref.get() else {
            return;
        };

        if let Ok(Some(list)) = content.query_selector("[role=listbox]") {
            if selection.multiple {
                let _ = list.set_attribute("aria-multiselectable", "true");
            } else {
                let _ = list.remove_attribute("aria-multiselectable");
            }
        }
    });

    view! {
        <div
            node_ref=floating_ref
            style:position=move || floating_styles.get().style_position()
            style:top=move || floating_styles.get().style_top()
            style:left=move || floating_styles.get().style_left()
            style:transform=move || floating_styles.get().style_transform()
            style:will-change=move || floating_styles.get().style_will_change()
            style:visibility=move || (!is_positioned.get()).then_some("hidden")
            style:min-width=move || {
                let width = ctx
                    .trigger_ref
                    .get()
                    .map(|trigger| trigger.get_bounding_client_rect().width())
                    .unwrap_or(0.0);
                format!("{width}px")
            }
            class="fixed z-50 pointer-events-none"
        >
            <div
                id=move || ctx.content_id.get()
                aria-labelledby=move || ctx.trigger_id.get()
                data-slot="combobox-content"
                data-state=move || {
                    if ctx.is_open.get() && is_positioned.get() { "open" } else { "closed" }
                }
                data-side=move || match placement.get() {
                    Placement::Top | Placement::TopStart | Placement::TopEnd => "top",
                    Placement::Left | Placement::LeftStart | Placement::LeftEnd => "left",
                    Placement::Right | Placement::RightStart | Placement::RightEnd => "right",
                    _ => "bottom",
                }
                class=class
            >
                // The list is a command palette, so the search, the filtering and the arrow keys
                // are the ones documented there.
                <CommandRoot should_filter=should_filter class="contents">
                    {children()}
                </CommandRoot>
            </div>
        </div>
    }
}

#[component]
pub fn ComboboxItemRoot(
    /// What is written into the combobox's value when this item is chosen, and what the list
    /// matches the search against.
    #[prop(into)]
    value: String,
    /// What the trigger shows once this item is chosen. Empty means the value itself.
    #[prop(optional, into)]
    label: Signal<String>,
    #[prop(optional, into)] keywords: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// Run after the value has been written, with the item's value.
    #[prop(optional, into)]
    on_select: Option<Callback<String>>,
    /// Whether choosing the item again clears the selection, as a filter chip does.
    #[prop(into, default = true.into())]
    deselectable: Signal<bool>,
    /// What makes this item look chosen, when the combobox's own value is not the answer — a
    /// multi-select keeps a list of its own, and several items are ticked at once.
    ///
    /// Given, the item stops writing `value` and `display_value`: a caller that says what
    /// "chosen" means owns where it is kept, so choosing the item runs `on_select` and nothing
    /// else.
    #[prop(default = None, into)]
    selected: Option<Signal<bool>>,
    /// Shows "some, not all" in place of `selected`, for a tri-state list such as a group heading
    /// over items that are only partly chosen: `data-state="indeterminate"` on the indicator.
    /// Pair it with `selected`, so the caller is the one who decides what a click does.
    #[prop(optional, into)]
    indeterminate: Signal<bool>,
    /// Whether choosing this item closes the layer, over what the root says. Unset, it follows the
    /// root: closed for a single choice, open for a multi-select.
    #[prop(optional, into)]
    close_on_select: MaybeProp<bool>,
    #[prop(optional, into)] class: Signal<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = use_combobox();
    let selection = use_combobox_selection();

    let item_value = StoredValue::new(value.clone());

    let state = Signal::derive(move || {
        if indeterminate.get() {
            return ComboboxItemState::Indeterminate;
        }

        let chosen = match selected {
            Some(selected) => selected.get(),
            None if selection.multiple => item_value
                .with_value(|value| selection.values.with(|values| values.contains(value))),
            None => item_value
                .with_value(|value| ctx.value.with(|chosen| chosen.as_deref() == Some(value))),
        };

        if chosen {
            ComboboxItemState::Checked
        } else {
            ComboboxItemState::Unchecked
        }
    });
    let is_selected = Signal::derive(move || state.get() == ComboboxItemState::Checked);

    let select = Callback::new(move |value: String| {
        if selected.is_none() {
            if selection.multiple {
                selection.values.update(|values| {
                    match values.iter().position(|chosen| *chosen == value) {
                        Some(index) => {
                            values.remove(index);
                        }
                        None => values.push(value.clone()),
                    }
                });
            } else if deselectable.get_untracked() && is_selected.get_untracked() {
                ctx.value.set(None);
                ctx.display_value.set(None);
            } else {
                let label = label.get_untracked();
                ctx.display_value.set(Some(if label.is_empty() {
                    value.clone()
                } else {
                    label
                }));
                ctx.value.set(Some(value.clone()));
            }
        }

        if close_on_select
            .get_untracked()
            .unwrap_or_else(|| selection.close_on_select.get_untracked())
        {
            ctx.close();
        }

        if let Some(on_select) = on_select {
            on_select.run(value);
        }
    });

    view! {
        <Provider value=ComboboxItemContext { state }>
            <CommandItemRoot
                value=value
                keywords=keywords
                disabled=disabled
                selected=is_selected
                on_select=select
                on:mousedown=|e: leptos::ev::MouseEvent| e.prevent_default()
                class=class
            >
                {children()}
            </CommandItemRoot>
        </Provider>
    }
}

/// The mark an item wears when it is chosen: a span that is always rendered and says where the
/// item stands in `data-state` (`checked`, `unchecked`, `indeterminate`), so a stylesheet decides
/// what is visible. Put the glyph for each state inside and show it from that attribute. Inside a
/// [`ComboboxItemRoot`] only.
#[component]
pub fn ComboboxItemIndicatorRoot(
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let item = use_combobox_item();

    view! {
        <span
            data-slot="combobox-item-indicator-root"
            aria-hidden="true"
            data-state=move || item.state.get().as_str()
            class=class
        >
            {children.map(|children| children())}
        </span>
    }
}
