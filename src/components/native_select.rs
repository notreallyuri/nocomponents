use crate::utils::controllable::forward;
use crate::{
    cn,
    primitives::native_select::{
        NativeSelectOptGroupRoot, NativeSelectOptionRoot, NativeSelectRoot,
    },
};
use leptos::{ev, prelude::*};

#[derive(Default, Clone, Copy)]
pub enum NativeSelectSize {
    Sm,
    #[default]
    Default,
}

impl NativeSelectSize {
    fn as_class(&self) -> &'static str {
        match self {
            NativeSelectSize::Sm => "h-7 text-[0.8rem]",
            NativeSelectSize::Default => "h-8 text-sm",
        }
    }
}

#[component]
pub fn NativeSelect(
    #[prop(optional, into)] size: Signal<NativeSelectSize>,
    #[prop(optional, into)] class: Signal<String>,
    #[prop(default = None, into)] model: Option<RwSignal<String>>,
    #[prop(optional, into)] value: Signal<String>,
    #[prop(optional, into)] default_value: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] id: Signal<String>,
    #[prop(optional, into)] name: Signal<String>,
    #[prop(optional, into)] required: Signal<bool>,
    #[prop(optional, into)] form: Signal<String>,
    #[prop(optional, into)] on_blur: Option<Callback<ev::FocusEvent>>,
    #[prop(optional, into)] on_change: Option<Callback<String>>,
    children: Children,
) -> impl IntoView {
    view! {
        <NativeSelectRoot
            id=id
            model=model
            value=value
            default_value=default_value
            disabled=disabled
            name=name
            required=required
            form=form
            on_blur=forward(on_blur)
            on_change=forward(on_change)
            class=move || {
                cn!(
                    "w-full appearance-none rounded-lg border border-input bg-transparent py-1 pr-8 pl-2.5 transition-colors outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:bg-input/50 disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:bg-input/30 dark:disabled:bg-input/80 [&>optgroup]:bg-popover [&>option]:bg-popover",
                    "bg-no-repeat [background-position:right_0.625rem_center] [background-size:1rem_1rem]",
                    "[background-image:url(data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220%200%2024%2024%22%20fill=%22none%22%20stroke=%22%23737373%22%20stroke-width=%222%22%20stroke-linecap=%22square%22%20stroke-linejoin=%22miter%22%3E%3Cpath%20d=%22m6%209%206%206%206-6%22/%3E%3C/svg%3E)]",
                    "dark:[background-image:url(data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220%200%2024%2024%22%20fill=%22none%22%20stroke=%22%23a3a3a3%22%20stroke-width=%222%22%20stroke-linecap=%22square%22%20stroke-linejoin=%22miter%22%3E%3Cpath%20d=%22m6%209%206%206%206-6%22/%3E%3C/svg%3E)]",
                    size.get().as_class(),
                    class.get()
                )
            }
        >
            {children()}
        </NativeSelectRoot>
    }
}

#[component]
pub fn NativeSelectOption(
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional, into)] value: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <NativeSelectOptionRoot class=class value=value disabled=disabled>
            {children()}
        </NativeSelectOptionRoot>
    }
}

#[component]
pub fn NativeSelectOptGroup(
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional, into)] label: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <NativeSelectOptGroupRoot class=class label=label disabled=disabled>
            {children()}
        </NativeSelectOptGroupRoot>
    }
}
