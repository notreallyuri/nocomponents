//! A label that appears on hover or focus.
//!
//! Shares the floating layer but not its trigger: a tooltip controls nothing, so it announces
//! `aria-describedby` rather than `aria-expanded` (see [`TriggerAria`]).
//!
//! The delays are the design. `delay` keeps a sweep across a toolbar from flashing a row of them;
//! the shorter `close_delay` keeps the gap between trigger and content from dismissing it.

use crate::{
    primitives::floating::{
        FloatingContext, FloatingPortal, FloatingRoot, TriggerAria, floating_options,
        side_placement,
    },
    utils::{
        controllable::controllable,
        types::{Align, AnchorRender, Side, SideOffset},
    },
};
use floating_ui_leptos::{Placement, UseFloatingReturn, use_floating};
use leptos::{context::Provider, either::Either, ev, prelude::*};
use leptos_node_ref::AnyNodeRef;
use std::time::Duration;

pub type TooltipContext = FloatingContext;

pub fn use_tooltip() -> TooltipContext {
    expect_context::<TooltipContext>()
}

/// The open and close delays, in milliseconds, shared with the trigger through context.
#[derive(Clone, Copy)]
struct TooltipDelays {
    open: Signal<u64>,
    close: Signal<u64>,
}

#[component]
pub fn TooltipRoot(
    #[prop(optional, into)] class: Signal<String>,
    /// How long the pointer has to rest on the trigger before the tooltip opens.
    #[prop(into, default = 400u64.into())]
    delay: Signal<u64>,
    /// The grace period after leaving, so a gap between trigger and content is survivable.
    #[prop(into, default = 100u64.into())]
    close_delay: Signal<u64>,
    #[prop(optional)] context: Option<TooltipContext>,
    /// Whether the tooltip is open, held by the caller. Omit it and the root keeps its own.
    #[prop(default = None, into)]
    open: Option<RwSignal<bool>>,
    /// Whether the tooltip starts open. Ignored when `open` is given.
    #[prop(optional)]
    default_open: bool,
    /// Called with the new value whenever the tooltip opens or closes, however that came about.
    #[prop(optional, into)]
    on_open_change: Option<Callback<bool>>,
    children: ChildrenFn,
) -> impl IntoView {
    let mut context = context.unwrap_or_default();
    context.is_open = controllable(open, default_open, on_open_change);
    let stored_children = StoredValue::new(children);

    view! {
        <FloatingRoot class=class context=context trigger_aria=TriggerAria::Describes>
            <Provider value=TooltipDelays {
                open: delay,
                close: close_delay,
            }>{stored_children.with_value(|children| children())}</Provider>
        </FloatingRoot>
    }
}

#[component]
pub fn TooltipTriggerRoot(
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// Render the trigger as something else — usually a `Button`. The node ref must be forwarded,
    /// or the tooltip has nothing to anchor to.
    #[prop(default = None, into)]
    render: Option<Callback<AnchorRender, AnyView>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = use_tooltip();
    let delays = expect_context::<TooltipDelays>();

    let pending: StoredValue<Option<TimeoutHandle>> = StoredValue::new(None);
    let cancel = move || {
        if let Some(handle) = pending.get_value() {
            handle.clear();
            pending.set_value(None);
        }
    };

    let schedule = move |open: bool| {
        cancel();
        let delay = if open {
            delays.open.get_untracked()
        } else {
            delays.close.get_untracked()
        };
        if let Ok(handle) =
            set_timeout_with_handle(move || ctx.is_open.set(open), Duration::from_millis(delay))
        {
            pending.set_value(Some(handle));
        }
    };

    on_cleanup(cancel);

    let show = move || {
        if !disabled.get_untracked() {
            schedule(true);
        }
    };
    let hide = move || schedule(false);

    view! {
        <div
            data-slot="tooltip-trigger"
            class=class
            on:pointerenter=move |_| show()
            on:pointerleave=move |_| hide()
            // Focus counts as hovering: a tooltip that only answers to a pointer is invisible to
            // anyone driving the page from the keyboard.
            on:focusin=move |_| show()
            on:focusout=move |_| hide()
            // Pressing the trigger dismisses it — the tooltip has done its job by then, and it
            // would otherwise sit over whatever the click opened.
            on:click=move |_: ev::MouseEvent| {
                cancel();
                ctx.is_open.set(false);
            }
        >
            {match render {
                Some(render) => {
                    Either::Left(
                        render
                            .run(AnchorRender {
                                node_ref: ctx.trigger_ref,
                            }),
                    )
                }
                None => {
                    Either::Right(
                        view! {
                            <span node_ref=ctx
                                .trigger_ref>{children.map(|children| children())}</span>
                        },
                    )
                }
            }}
        </div>
    }
}

#[component]
pub fn TooltipPortalRoot(
    /// Mount the layer in this element instead of `<body>` — a sticky or fixed ancestor it should
    /// move with. The fullscreen element still wins when the container is not inside it.
    #[prop(default = None)]
    container: Option<AnyNodeRef>,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = use_tooltip();
    let stored_children = StoredValue::new(children);

    view! {
        <FloatingPortal container=container>
            <Show when=move || ctx.is_mounted.get()>{stored_children.with_value(|c| c())}</Show>
        </FloatingPortal>
    }
}

#[component]
pub fn TooltipContentRoot(
    #[prop(into, default = Side::Top.into())] side: Signal<Side>,
    #[prop(optional, into)] align: Signal<Align>,
    #[prop(into, default = SideOffset(6.0).into())] side_offset: Signal<SideOffset>,
    #[prop(optional, into)] class: Signal<String>,
    children: Children,
) -> impl IntoView {
    let ctx = use_tooltip();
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

    view! {
        <div
            node_ref=floating_ref
            style:position=move || floating_styles.get().style_position()
            style:top=move || floating_styles.get().style_top()
            style:left=move || floating_styles.get().style_left()
            style:transform=move || floating_styles.get().style_transform()
            style:will-change=move || floating_styles.get().style_will_change()
            style:visibility=move || (!is_positioned.get()).then_some("hidden")
            class="fixed z-50 w-max pointer-events-none"
        >
            <div
                id=move || ctx.content_id.get()
                role="tooltip"
                data-slot="tooltip-content"
                data-state=move || {
                    if ctx.is_open.get() && is_positioned.get() { "open" } else { "closed" }
                }
                data-side=move || match placement.get() {
                    Placement::Top | Placement::TopStart | Placement::TopEnd => "top",
                    Placement::Bottom | Placement::BottomStart | Placement::BottomEnd => "bottom",
                    Placement::Left | Placement::LeftStart | Placement::LeftEnd => "left",
                    Placement::Right | Placement::RightStart | Placement::RightEnd => "right",
                }
                class=class
            >
                {children()}
            </div>
        </div>
    }
}
