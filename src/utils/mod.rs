pub mod cn;
pub mod controllable;
pub mod form;
pub mod icon;
pub mod image;
pub mod listen;
pub mod modality;
pub mod scroll_lock;
pub mod selection;
pub mod sheet;
pub mod types;

pub use nocomponents_core::{color, date, gestures, gif, menu_stack, settle, viewport, zoom};

#[cfg(feature = "highlight")]
pub use nocomponents_core::highlight;

#[cfg(feature = "theme")]
pub mod theme;

use floating_ui_leptos::Placement;
use leptos::{context::Provider, ev, prelude::*};
use std::{
    cell::Cell,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use types::{Align, Side};

thread_local! {
    static NEXT_ID: Cell<u64> = const { Cell::new(0) };
}

#[derive(Clone, Default)]
struct IdCounter(Arc<AtomicU64>);

static ID_INIT: Mutex<()> = Mutex::new(());

/// Whether the current execution is running in a real browser environment.
pub(crate) fn is_browser() -> bool {
    cfg!(target_arch = "wasm32") && !leptos::prelude::is_server()
}

/// Whether render-time code may inspect browser APIs (`localStorage`, `matchMedia`, `Intl`)
/// without causing a server panic or a hydration mismatch against SSR markup.
pub(crate) fn can_read_browser_during_render() -> bool {
    #[cfg(any(feature = "ssr", feature = "hydrate"))]
    {
        if !is_browser() {
            return false;
        }
        Owner::current_shared_context()
            .map(|sc| sc.is_browser() && !sc.during_hydration())
            .unwrap_or(true)
    }

    #[cfg(not(any(feature = "ssr", feature = "hydrate")))]
    {
        is_browser()
    }
}

/// Starts a fresh per-render id sequence in the current reactive [`Owner`].
///
/// [`next_id`] automatically attaches a counter to the root [`Owner`] so concurrent SSR requests
/// never share a counter. Call this (or mount [`IdProvider`]) when an isolated subtree such as a
/// Leptos island should own its own sequence.
pub fn provide_id_context() {
    provide_context(IdCounter::default());
}

/// Scopes [`next_id`] to a fresh sequence for everything inside `children`.
#[component]
pub fn IdProvider(children: Children) -> impl IntoView {
    view! { <Provider value=IdCounter::default()>{children()}</Provider> }
}

fn next_id_value() -> u64 {
    if let Some(counter) = use_context::<IdCounter>() {
        return counter.0.fetch_add(1, Ordering::Relaxed);
    }

    if let Some(mut root) = Owner::current() {
        while let Some(parent) = root.parent() {
            root = parent;
        }
        let counter = root.with(|| {
            let _guard = ID_INIT.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(counter) = use_context::<IdCounter>() {
                counter
            } else {
                let counter = IdCounter::default();
                provide_context(counter.clone());
                counter
            }
        });
        return counter.0.fetch_add(1, Ordering::Relaxed);
    }

    NEXT_ID.with(|next| {
        let n = next.get();
        next.set(n + 1);
        n
    })
}

/// A document-unique id, for the `aria-*` attributes that have to point at another element.
///
/// Components mint their own rather than asking callers for one: `aria-labelledby` needs an id on
/// the label whether or not anybody wanted to write one.
pub fn next_id(prefix: &str) -> String {
    let n = next_id_value();

    format!("nc-{prefix}-{n}")
}

/// Whether a CSS media query matches, kept up to date as the window changes.
///
/// For the handful of decisions a class cannot make — a dialog that has to be a drawer on a
/// phone is a different *component*, not a different width — where the alternative is rendering
/// both and hiding one, which leaves two of everything in the DOM and two of everything focusable.
///
/// Listens for `resize` rather than to the `MediaQueryList` itself: the query is re-read on each
/// event, so what this says and what CSS is doing cannot drift apart.
pub fn use_media_query(query: &'static str) -> Signal<bool> {
    let initial = if can_read_browser_during_render() {
        query_matches(query)
    } else {
        false
    };
    let matches = RwSignal::new(initial);

    if is_browser() {
        Effect::new(move |_| {
            let now = query_matches(query);
            if matches.get_untracked() != now {
                matches.set(now);
            }
        });
    }

    let listener = window_event_listener(ev::resize, move |_| {
        let now = query_matches(query);
        if matches.get_untracked() != now {
            matches.set(now);
        }
    });

    on_cleanup(move || listener.remove());

    matches.into()
}

fn query_matches(query: &str) -> bool {
    window()
        .match_media(query)
        .ok()
        .flatten()
        .map(|query| query.matches())
        .unwrap_or(false)
}

pub fn get_placement(side: Side, align: Align) -> Placement {
    match (side, align) {
        (Side::Top, Align::Start) => Placement::TopStart,
        (Side::Top, Align::Center) => Placement::Top,
        (Side::Top, Align::End) => Placement::TopEnd,
        (Side::Bottom, Align::Start) => Placement::BottomStart,
        (Side::Bottom, Align::Center) => Placement::Bottom,
        (Side::Bottom, Align::End) => Placement::BottomEnd,
        (Side::Left, Align::Start) => Placement::LeftStart,
        (Side::Left, Align::Center) => Placement::Left,
        (Side::Left, Align::End) => Placement::LeftEnd,
        (Side::Right, Align::Start) => Placement::RightStart,
        (Side::Right, Align::Center) => Placement::Right,
        (Side::Right, Align::End) => Placement::RightEnd,
    }
}
