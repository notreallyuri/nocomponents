//! A button, and the second shape a button comes in.
//!
//! There is no state here and no context to publish. What makes this a primitive rather than a
//! bare `<button>` is the `disabled` it resolves — its own, or the field's around it — and that it
//! owns both shapes: `render` turns the button into whatever the caller returned, an `<a>` almost
//! always, since a link has to stay a link for middle-click and copy-address.
//!
//! An `<a>` has no `disabled` attribute to wear, so for that shape the state is written onto the
//! node as `aria-disabled` and `data-disabled` instead. That is the trick
//! [`crate::primitives::floating`] uses for its trigger's ARIA and for the same reason: the
//! element belongs to the caller, and the node ref is all the shapes have in common.
//!
//! `type` is a prop rather than an attribute left to the caller because HTML's default is
//! `submit` — a button that means nothing in particular submits the form it happens to be inside.
//! Here the default is [`ButtonType::Button`] and a submit is asked for by name.

use crate::{
    primitives::field::field_disabled,
    utils::{form::non_empty, types::StyledRender},
};
use leptos::{
    either::Either,
    ev,
    prelude::*,
    wasm_bindgen::{JsCast, closure::Closure},
};
use leptos_node_ref::AnyNodeRef;
use send_wrapper::SendWrapper;
use web_sys::{Element, MouseEvent};

/// What the button does to a form around it.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum ButtonType {
    /// Nothing on its own — the default here, though not HTML's.
    #[default]
    Button,
    Submit,
    Reset,
}

impl ButtonType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ButtonType::Button => "button",
            ButtonType::Submit => "submit",
            ButtonType::Reset => "reset",
        }
    }
}

#[component]
pub fn ButtonRoot(
    /// Pass one in when something outside needs this element too — a floating layer measuring the
    /// trigger it hangs off, say.
    #[prop(default = None, into)]
    node_ref: Option<AnyNodeRef>,
    #[prop(optional, into)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(optional, into)] class: Signal<String>,
    /// Resolved against any [`crate::primitives::field`] around it, so a button inside a disabled
    /// field is disabled without being told twice.
    #[prop(optional, into)]
    disabled: Signal<bool>,
    #[prop(optional)] r#type: ButtonType,
    /// Render as something else. Handed the class this would have rendered, the node ref the
    /// state attributes go on, and the resolved `disabled` — a link cannot wear the attribute, so
    /// what it does about it is the caller's to decide.
    #[prop(default = None, into)]
    render: Option<Callback<StyledRender, AnyView>>,
    #[prop(default = None)] children: Option<ChildrenFn>,
    /// The accessible name, for a button whose only content is an icon. Empty leaves it to the
    /// content. Written onto the caller's element too when `render` is used.
    #[prop(optional, into)]
    aria_label: Signal<String>,
    #[prop(optional, into)] id: Signal<String>,
    /// What the button submits under, with `value`, when it is the one that submitted a form.
    #[prop(optional, into)]
    name: Signal<String>,
    #[prop(optional, into)] value: Signal<String>,
) -> impl IntoView {
    let node_ref = node_ref.unwrap_or_default();
    let disabled = field_disabled(disabled);

    // The element is the caller's, so the attributes go onto the node rather than being declared
    // here — the same shape `sidebar` and `floating` use for their own.
    if render.is_some() {
        Effect::new(move |_| {
            let Some(el) = node_ref.get() else {
                return;
            };

            let _ = el.set_attribute("data-slot", "button");
            match non_empty(aria_label) {
                Some(label) => {
                    let _ = el.set_attribute("aria-label", &label);
                }
                None => {
                    let _ = el.remove_attribute("aria-label");
                }
            }
            if let Some(id) = non_empty(id) {
                let _ = el.set_attribute("id", &id);
            }

            if disabled.get() {
                let _ = el.set_attribute("aria-disabled", "true");
                let _ = el.set_attribute("data-disabled", "true");
            } else {
                let _ = el.remove_attribute("aria-disabled");
                let _ = el.remove_attribute("data-disabled");
            }
        });
    }

    // Refused here rather than left to the styled layer's `disabled:pointer-events-none`: the
    // classes are the caller's to replace, and a button someone else styled has to refuse it too.
    let handle_click = move |ev: ev::MouseEvent| {
        if disabled.get() {
            ev.prevent_default();
            return;
        }

        if let Some(cb) = on_click {
            cb.run(ev);
        }
    };

    // The element is the caller's, so `on_click` and the refusal ride in on a listener rather than
    // an `on:click` in the markup. Captured, so the refusal comes before any handler the caller put
    // on the same node, which would otherwise run on a button that is meant to be inert.
    if render.is_some() {
        let listener =
            StoredValue::new(None::<SendWrapper<(Element, Closure<dyn FnMut(MouseEvent)>)>>);

        Effect::new(move |_| {
            let Some(el) = node_ref.get() else {
                return;
            };
            if listener.with_value(|held| held.is_some()) {
                return;
            }

            let closure = Closure::<dyn FnMut(MouseEvent)>::new(move |ev: MouseEvent| {
                if disabled.get_untracked() {
                    ev.prevent_default();
                    ev.stop_immediate_propagation();
                    return;
                }

                if let Some(cb) = on_click {
                    cb.run(ev);
                }
            });

            let _ = el.add_event_listener_with_callback_and_bool(
                "click",
                closure.as_ref().unchecked_ref(),
                true,
            );
            listener.set_value(Some(SendWrapper::new((el, closure))));
        });

        on_cleanup(move || {
            if let Some(Some(held)) = listener.try_update_value(|held| held.take()) {
                let (el, closure) = held.take();
                let _ = el.remove_event_listener_with_callback_and_bool(
                    "click",
                    closure.as_ref().unchecked_ref(),
                    true,
                );
            }
        });
    }

    match render {
        Some(render_fn) => Either::Left(render_fn.run(StyledRender {
            class,
            node_ref,
            disabled,
        })),
        None => Either::Right(view! {
            <button
                data-slot="button"
                type=r#type.as_str()
                node_ref=node_ref
                aria-label=move || non_empty(aria_label)
                id=move || non_empty(id)
                name=move || non_empty(name)
                value=move || non_empty(value)
                disabled=move || disabled.get()
                data-disabled=move || disabled.get().then_some("true")
                on:click=handle_click
                class=class
            >
                {children.map(|children| children())}
            </button>
        }),
    }
}
