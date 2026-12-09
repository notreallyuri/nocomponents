use crate::{
    components::{
        api_table::{ApiEntry, ApiReference, Prop},
        demo_section::DemoSection,
    },
    layout::doc_layout::DocLayout,
};
use leptos::prelude::*;
use nocomponents::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        combobox::{Combobox, ComboboxContent, ComboboxItem, ComboboxTrigger, ComboboxValue},
        command::{CommandEmpty, CommandGroup, CommandInput, CommandList},
        label::Label,
    },
    utils::types::Align,
};

const DEFAULT: &str = r#"<Combobox>
    <ComboboxTrigger>
        <ComboboxValue placeholder="Select a framework…" />
    </ComboboxTrigger>
    <ComboboxContent>
        <CommandInput placeholder="Search framework…" />
        <CommandList>
            <CommandEmpty>"No framework found."</CommandEmpty>
            <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
            <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
            <ComboboxItem value="Nuxt.js">"Nuxt.js"</ComboboxItem>
            <ComboboxItem value="Remix">"Remix"</ComboboxItem>
            <ComboboxItem value="Astro">"Astro"</ComboboxItem>
        </CommandList>
    </ComboboxContent>
</Combobox>"#;

const LABELS: &str = r#"// The value is what the form sends; the label is what the button reads.
<ComboboxItem value="us-east-1" label="US East (N. Virginia)" keywords="virginia america">
    <div class="flex flex-col">
        <span>"US East (N. Virginia)"</span>
        <span class="text-xs text-muted-foreground">"us-east-1"</span>
    </div>
</ComboboxItem>"#;

const CONTROLLED: &str = r#"{
    let value = RwSignal::new(None::<String>);

    view! {
        <Combobox value=value>
            <ComboboxTrigger class="w-44" />
            <ComboboxContent align=Align::End>
                <CommandInput placeholder="Search status…" />
                <CommandList>
                    <CommandEmpty>"No status found."</CommandEmpty>
                    <ComboboxItem value="Backlog">"Backlog"</ComboboxItem>
                    <ComboboxItem value="In progress">"In progress"</ComboboxItem>
                    <ComboboxItem value="Done">"Done"</ComboboxItem>
                </CommandList>
            </ComboboxContent>
        </Combobox>
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            on:click=move |_| value.set(None)
        >
            "Reset"
        </Button>
    }
}"#;

const GROUPS: &str = r#"<ComboboxContent class="w-72">
    <CommandInput placeholder="Search…" />
    <CommandList>
        <CommandEmpty>"Nothing found."</CommandEmpty>
        <CommandGroup heading="Fruit">
            <ComboboxItem value="Apple" keywords="pome">"Apple"</ComboboxItem>
            <ComboboxItem value="Banana">"Banana"</ComboboxItem>
        </CommandGroup>
        <CommandGroup heading="Vegetable">
            <ComboboxItem value="Carrot">"Carrot"</ComboboxItem>
            <ComboboxItem value="Spinach" disabled=true>"Spinach"</ComboboxItem>
        </CommandGroup>
    </CommandList>
</ComboboxContent>"#;

const MULTIPLE: &str = r#"{
    let topics = RwSignal::new(vec!["Rust".to_string()]);

    let chips = Callback::new(|values: Vec<String>| {
        let extra = values.len().saturating_sub(2);
        view! {
            <span class="flex items-center gap-1">
                {values
                    .into_iter()
                    .take(2)
                    .map(|value| view! { <span class="rounded-sm bg-secondary px-1.5 py-0.5 text-xs">{value}</span> })
                    .collect_view()}
                {(extra > 0).then(|| view! { <span class="text-xs text-muted-foreground">{format!("+{extra}")}</span> })}
            </span>
        }
        .into_any()
    });

    view! {
        // `values` alone turns on multi-select, and the list stays open between choices.
        <Combobox values=topics>
            <ComboboxTrigger class="w-72">
                <ComboboxValue placeholder="Pick topics…" summary=chips />
            </ComboboxTrigger>
            <ComboboxContent>
                <CommandInput placeholder="Search topics…" />
                <CommandList>
                    <CommandEmpty>"No topic found."</CommandEmpty>
                    <ComboboxItem value="Rust">"Rust"</ComboboxItem>
                    <ComboboxItem value="WebAssembly">"WebAssembly"</ComboboxItem>
                    <ComboboxItem value="Accessibility">"Accessibility"</ComboboxItem>
                    <ComboboxItem value="Design systems">"Design systems"</ComboboxItem>
                </CommandList>
            </ComboboxContent>
        </Combobox>
    }
}"#;

const MARKER: &str = r#"{
    let toppings = RwSignal::new(vec!["Cheese".to_string()]);
    let all = Signal::derive(move || toppings.with(|t| t.len() == TOPPINGS.len()));
    let some = Signal::derive(move || toppings.with(|t| !t.is_empty() && t.len() < TOPPINGS.len()));

    let toggle_all = Callback::new(move |_: String| {
        if all.get_untracked() {
            toppings.set(Vec::new());
        } else {
            toppings.set(TOPPINGS.iter().map(|t| t.to_string()).collect());
        }
    });

    let count = Callback::new(|values: Vec<String>| {
        view! { {format!("{} toppings", values.len())} }.into_any()
    });

    view! {
        <Combobox values=toppings>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Toppings…" summary=count />
            </ComboboxTrigger>
            <ComboboxContent>
                <CommandInput placeholder="Search toppings…" />
                <CommandList>
                    // Given `selected`, the item writes nothing: what a click means is the caller's.
                    <ComboboxItem value="All" selected=all indeterminate=some on_select=toggle_all>
                        "Select all"
                    </ComboboxItem>
                    {TOPPINGS
                        .iter()
                        .map(|topping| {
                            view! {
                                <ComboboxItem
                                    value=*topping
                                    icon=ViewFn::from(|| view! { <span class="size-2 rounded-full bg-primary" /> })
                                >
                                    {*topping}
                                </ComboboxItem>
                            }
                        })
                        .collect_view()}
                </CommandList>
            </ComboboxContent>
        </Combobox>
    }
}"#;

const TOPPINGS: &[&str] = &["Cheese", "Mushroom", "Olives", "Basil"];

const REGIONS: &[(&str, &str, &str)] = &[
    ("us-east-1", "US East (N. Virginia)", "virginia america"),
    ("us-west-2", "US West (Oregon)", "oregon america"),
    ("eu-west-1", "Europe (Ireland)", "ireland dublin"),
    ("eu-central-1", "Europe (Frankfurt)", "germany"),
    ("sa-east-1", "South America (São Paulo)", "brazil brasil"),
];

const API: &[ApiEntry] = &[
    ApiEntry {
        name: "Combobox",
        description: "The root. Owns the chosen value and the floating layer; everything below reads it from context.",
        props: &[
            Prop {
                name: "value",
                ty: "Option<RwSignal<Option<String>>>",
                default: "None",
                description: "The chosen value, held by the caller. Pass one to read the selection or to preset it.",
            },
            Prop {
                name: "default_value",
                ty: "Option<String>",
                default: "None",
                description: "The value to start with, as in `default_value=\"apple\"`. Ignored when `value` is given.",
            },
            Prop {
                name: "on_value_change",
                ty: "Option<Callback<Option<String>>>",
                default: "None",
                description: "Called with the new value whenever it changes, including when the signal passed as `value` is written from outside.",
            },
            Prop {
                name: "display_value",
                ty: "RwSignal<Option<String>>",
                default: "None",
                description: "What the trigger shows for that value, when the two differ. An item sets it as it is chosen; preset it alongside `value` for a selection that arrives from outside.",
            },
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the wrapper's classes.",
            },
            Prop {
                name: "name",
                ty: "Signal<String>",
                default: "\"\"",
                description: "The name the chosen value is submitted under, through a hidden input. Empty leaves it out. There is no `required`: a hidden input is exempt from validation.",
            },
            Prop {
                name: "form",
                ty: "Signal<String>",
                default: "\"\"",
                description: "The `id` of a `<form>` it belongs to when it is not inside one. Empty means the one around it.",
            },
            Prop {
                name: "open",
                ty: "Option<RwSignal<bool>>",
                default: "None",
                description: "Pass one to drive the list from outside or to watch it; omit it and the root owns the signal.",
            },
            Prop {
                name: "default_open",
                ty: "bool",
                default: "false",
                description: "Whether the list starts open. Ignored when `open` is given.",
            },
            Prop {
                name: "on_open_change",
                ty: "Option<Callback<bool>>",
                default: "None",
                description: "Called with the new value whenever the list opens or closes, including when the signal passed as `open` is written from outside.",
            },
            Prop {
                name: "multiple",
                ty: "bool",
                default: "false",
                description: "Several items can be chosen at once. Implied by `values`. The chosen values are then a list, not `value`, and `name` submits one hidden input per value.",
            },
            Prop {
                name: "values",
                ty: "Option<RwSignal<Vec<String>>>",
                default: "None",
                description: "The chosen values of a multi-select, in the order they were chosen, held by the caller. Passing one turns `multiple` on.",
            },
            Prop {
                name: "default_values",
                ty: "Vec<String>",
                default: "[]",
                description: "The values a multi-select starts with. Ignored when `values` is given.",
            },
            Prop {
                name: "on_values_change",
                ty: "Option<Callback<Vec<String>>>",
                default: "None",
                description: "Called with the new list whenever the chosen values change, including when the signal passed as `values` is written from outside.",
            },
            Prop {
                name: "close_on_select",
                ty: "MaybeProp<bool>",
                default: "unset",
                description: "Whether choosing an item closes the list, for every item that does not say. Unset, a single choice closes it and a multi-select keeps it open.",
            },
            Prop {
                name: "children",
                ty: "ChildrenFn",
                default: "",
                description: "A trigger and a content.",
            },
        ],
    },
    ApiEntry {
        name: "ComboboxTrigger",
        description: "The button. An outline `Button` carrying the current value and a chevron, unless `render` says otherwise.",
        props: &[
            Prop {
                name: "size",
                ty: "Signal<ButtonSize>",
                default: "Default",
                description: "Forwarded to the underlying `Button`.",
            },
            Prop {
                name: "variant",
                ty: "Signal<ButtonVariant>",
                default: "Outline",
                description: "Forwarded to the underlying `Button`.",
            },
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the button's classes; where to change the `w-56` default width.",
            },
            Prop {
                name: "disabled",
                ty: "Signal<bool>",
                default: "false",
                description: "Rendered as the `disabled` attribute.",
            },
            Prop {
                name: "render",
                ty: "Option<Callback<(AnyNodeRef, Callback<MouseEvent>), AnyView>>",
                default: "None",
                description: "Render the trigger as something else. Forward the node ref — it is what the list is positioned against.",
            },
            Prop {
                name: "children",
                ty: "Option<ChildrenFn>",
                default: "None",
                description: "The button's contents. A `ComboboxValue` when left out.",
            },
            Prop {
                name: "icon",
                ty: "Option<ViewFn>",
                default: "ChevronDown",
                description: "The glyph, in place of the chevron. Any view — an `Icon`, an SVG of your own; see Icons.",
            },
        ],
    },
    ApiEntry {
        name: "ComboboxValue",
        description: "The chosen label, or the placeholder. Carries `data-placeholder` while nothing is chosen.",
        props: &[
            Prop {
                name: "placeholder",
                ty: "Signal<String>",
                default: "\"Select…\"",
                description: "Shown while nothing is chosen.",
            },
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the label's classes.",
            },
            Prop {
                name: "summary",
                ty: "Option<Callback<Vec<String>, AnyView>>",
                default: "None",
                description: "What the trigger shows once a multi-select has values: chips, a count, anything. Left out, the values are joined with commas. Ignored for a single choice.",
            },
        ],
    },
    ApiEntry {
        name: "ComboboxContent",
        description: "The floating list: a command palette in a popover, at least as wide as the trigger. Portalled, and mounted only while open.",
        props: &[
            Prop {
                name: "side",
                ty: "Signal<Side>",
                default: "Side::Bottom",
                description: "One of: Left, Right, Bottom, Top.",
            },
            Prop {
                name: "align",
                ty: "Signal<Align>",
                default: "Start",
                description: "One of: Start, Center, End.",
            },
            Prop {
                name: "side_offset",
                ty: "Signal<SideOffset>",
                default: "SideOffset(4.0)",
                description: "Distance from the trigger, in pixels.",
            },
            Prop {
                name: "should_filter",
                ty: "Signal<bool>",
                default: "true",
                description: "Off when the list arrives already narrowed, as an async search does. Forwarded to the command root inside.",
            },
            Prop {
                name: "auto_focus",
                ty: "Signal<bool>",
                default: "true",
                description: "Whether the search box takes focus when the list opens. It keeps trying for a quarter of a second, checking that focus landed, and stops at once if focus is already inside the list or the list closes. Off for a list that must leave focus where it was.",
            },
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the surface's classes; where to set a width wider than the trigger's.",
            },
            Prop {
                name: "container",
                ty: "Option<AnyNodeRef>",
                default: "None",
                description: "Mount the layer in this element instead of `<body>` — a sticky or fixed ancestor it should move with, so scrolling does not leave it behind until the next position update. A fullscreen element still wins when the container is not inside it.",
            },
            Prop {
                name: "children",
                ty: "ChildrenFn",
                default: "",
                description: "`CommandInput`, `CommandList` and the items. Re-run on each mount, hence `ChildrenFn`.",
            },
        ],
    },
    ApiEntry {
        name: "ComboboxItem",
        description: "One option. A command item that writes the combobox's value and closes the list, and shows a check while it is the chosen one. In a multi-select it toggles itself in the list and leaves the list open. `selected`, `indeterminate` and `close_on_select` hand each of those to the caller.",
        props: &[
            Prop {
                name: "value",
                ty: "String",
                default: "",
                description: "What is written into the combobox's value, and what the search matches against.",
            },
            Prop {
                name: "label",
                ty: "Signal<String>",
                default: "\"\"",
                description: "What the trigger reads once this item is chosen. Empty means the value itself.",
            },
            Prop {
                name: "keywords",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Extra words the item can be found by but which are not shown.",
            },
            Prop {
                name: "disabled",
                ty: "Signal<bool>",
                default: "false",
                description: "Skipped by the arrows and unclickable.",
            },
            Prop {
                name: "on_select",
                ty: "Option<Callback<String>>",
                default: "None",
                description: "Run after the value has been written, with the item's value.",
            },
            Prop {
                name: "deselectable",
                ty: "Signal<bool>",
                default: "true",
                description: "Whether choosing the item again clears the selection, as a filter chip does.",
            },
            Prop {
                name: "selected",
                ty: "Option<Signal<bool>>",
                default: "None",
                description: "What makes this item look chosen, when the combobox's own value is not the answer — a multi-select keeps a list of its own and ticks several at once. Given, the item stops writing `value` and `display_value`: choosing it runs `on_select` and nothing else.",
            },
            Prop {
                name: "indeterminate",
                ty: "Signal<bool>",
                default: "false",
                description: "Shows \"some, not all\" over `selected`: `data-state=\"indeterminate\"` on the indicator and the `indeterminate_icon` in place of the check. Pair it with `selected`, so the caller decides what a click does.",
            },
            Prop {
                name: "close_on_select",
                ty: "MaybeProp<bool>",
                default: "unset",
                description: "Whether choosing this item closes the layer, over what the root says. Unset, it follows the root.",
            },
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the item's classes.",
            },
            Prop {
                name: "children",
                ty: "ChildrenFn",
                default: "",
                description: "The item's contents. Re-run on each mount, hence `ChildrenFn`.",
            },
            Prop {
                name: "icon",
                ty: "Option<ViewFn>",
                default: "Check",
                description: "The glyph, in place of the check mark on the chosen item. Any view — an `Icon`, an SVG of your own; see Icons.",
            },
            Prop {
                name: "indeterminate_icon",
                ty: "Option<ViewFn>",
                default: "Minus",
                description: "The glyph, in place of the dash on an `indeterminate` item.",
            },
        ],
    },
];

#[component]
pub fn Page() -> impl IntoView {
    let framework = RwSignal::new(None::<String>);

    let region = RwSignal::new(Some("us-west-2".to_string()));
    let region_label = RwSignal::new(Some("US West (Oregon)".to_string()));

    let status = RwSignal::new(None::<String>);

    let topics = RwSignal::new(vec!["Rust".to_string()]);
    let chips = Callback::new(|values: Vec<String>| {
        let extra = values.len().saturating_sub(2);
        view! {
            <span class="flex items-center gap-1">
                {values
                    .into_iter()
                    .take(2)
                    .map(|value| {
                        view! {
                            <span class="rounded-sm bg-secondary px-1.5 py-0.5 text-xs">{value}</span>
                        }
                    })
                    .collect_view()}
                {(extra > 0)
                    .then(|| {
                        view! {
                            <span class="text-xs text-muted-foreground">{format!("+{extra}")}</span>
                        }
                    })}
            </span>
        }
        .into_any()
    });

    let toppings = RwSignal::new(vec!["Cheese".to_string()]);
    let all = Signal::derive(move || toppings.with(|t| t.len() == TOPPINGS.len()));
    let some = Signal::derive(move || toppings.with(|t| !t.is_empty() && t.len() < TOPPINGS.len()));
    let toggle_all = Callback::new(move |_: String| {
        if all.get_untracked() {
            toppings.set(Vec::new());
        } else {
            toppings.set(TOPPINGS.iter().map(|t| t.to_string()).collect());
        }
    });
    let count = Callback::new(|values: Vec<String>| {
        view! { {format!("{} toppings", values.len())} }.into_any()
    });

    view! {
        <DocLayout
            title="Combobox"
            description="A button that opens a searchable list and comes back with one value."
        >
            <div class="flex flex-col gap-8">
                <DemoSection
                    title="Default"
                    description="A command palette in a popover: the search, the filtering and the arrow keys are the palette's, so the parts inside are `CommandInput`, `CommandList` and `CommandEmpty`. The list opens at least as wide as the button, focus goes straight to the search box, and choosing the same item again clears the selection."
                    code=DEFAULT
                >
                    <div class="flex flex-wrap items-center gap-3">
                        <Combobox value=framework>
                            <ComboboxTrigger>
                                <ComboboxValue placeholder="Select a framework…" />
                            </ComboboxTrigger>
                            <ComboboxContent>
                                <CommandInput placeholder="Search framework…" />
                                <CommandList>
                                    <CommandEmpty>"No framework found."</CommandEmpty>
                                    <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
                                    <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
                                    <ComboboxItem value="Nuxt.js">"Nuxt.js"</ComboboxItem>
                                    <ComboboxItem value="Remix">"Remix"</ComboboxItem>
                                    <ComboboxItem value="Astro">"Astro"</ComboboxItem>
                                </CommandList>
                            </ComboboxContent>
                        </Combobox>
                        <span class="text-sm text-muted-foreground">
                            {move || match framework.get() {
                                Some(value) => format!("Chose: {value}"),
                                None => "Nothing chosen.".to_string(),
                            }}
                        </span>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Labels"
                    description="An item's value is what the selection is reported as; its label is what the button reads. Give an item a `label` whenever the two differ, and preset `display_value` beside `value` for a selection that arrives from outside — the items that know the labels do not exist until the list first opens."
                    code=LABELS
                >
                    <div class="flex flex-wrap items-center gap-3">
                        <Combobox value=region display_value=region_label>
                            <ComboboxTrigger />
                            <ComboboxContent class="w-72">
                                <CommandInput placeholder="Search regions…" />
                                <CommandList>
                                    <CommandEmpty>"No region found."</CommandEmpty>
                                    {REGIONS
                                        .iter()
                                        .map(|(value, label, keywords)| {
                                            view! {
                                                <ComboboxItem value=*value label=*label keywords=*keywords>
                                                    <div class="flex flex-col">
                                                        <span>{*label}</span>
                                                        <span class="text-xs text-muted-foreground">{*value}</span>
                                                    </div>
                                                </ComboboxItem>
                                            }
                                        })
                                        .collect_view()}
                                </CommandList>
                            </ComboboxContent>
                        </Combobox>
                        <span class="font-mono text-sm text-muted-foreground">
                            {move || region.get().unwrap_or_else(|| "—".to_string())}
                        </span>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Groups"
                    description="Groups, keywords and disabled items are the palette's, unchanged. A group whose items have all been filtered away takes itself out of the list."
                    code=GROUPS
                >
                    <div class="flex flex-col gap-2">
                        <Label>"Produce"</Label>
                        <Combobox>
                            <ComboboxTrigger>
                                <ComboboxValue placeholder="Pick something…" />
                            </ComboboxTrigger>
                            <ComboboxContent class="w-72">
                                <CommandInput placeholder="Search…" />
                                <CommandList>
                                    <CommandEmpty>"Nothing found."</CommandEmpty>
                                    <CommandGroup heading="Fruit">
                                        <ComboboxItem value="Apple" keywords="pome">
                                            "Apple"
                                        </ComboboxItem>
                                        <ComboboxItem value="Banana">"Banana"</ComboboxItem>
                                        <ComboboxItem value="Cherry" keywords="stone fruit">
                                            "Cherry"
                                        </ComboboxItem>
                                    </CommandGroup>
                                    <CommandGroup heading="Vegetable">
                                        <ComboboxItem value="Carrot">"Carrot"</ComboboxItem>
                                        <ComboboxItem value="Spinach" disabled=true>
                                            "Spinach"
                                        </ComboboxItem>
                                    </CommandGroup>
                                </CommandList>
                            </ComboboxContent>
                        </Combobox>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Controlled"
                    description="The value is a signal like any other, so a form can read it, reset it or drive it from elsewhere. `align=Align::End` hangs the list off the button's right edge instead of its left."
                    code=CONTROLLED
                >
                    <div class="flex flex-wrap items-center gap-3">
                        <Combobox value=status>
                            <ComboboxTrigger class="w-44" />
                            <ComboboxContent align=Align::End>
                                <CommandInput placeholder="Search status…" />
                                <CommandList>
                                    <CommandEmpty>"No status found."</CommandEmpty>
                                    <ComboboxItem value="Backlog">"Backlog"</ComboboxItem>
                                    <ComboboxItem value="In progress">"In progress"</ComboboxItem>
                                    <ComboboxItem value="Done">"Done"</ComboboxItem>
                                </CommandList>
                            </ComboboxContent>
                        </Combobox>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on:click=move |_| status.set(None)
                        >
                            "Reset"
                        </Button>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Multiple"
                    description="Pass `values` (or `multiple`) and the root keeps a list instead of one value: an item toggles itself in and out, the list stays open between choices, the listbox is `aria-multiselectable`, and `name` submits one hidden input per value. The trigger joins the values by default; `summary` on `ComboboxValue` takes over, here with chips."
                    code=MULTIPLE
                >
                    <div class="flex flex-wrap items-center gap-3">
                        <Combobox values=topics>
                            <ComboboxTrigger class="w-72">
                                <ComboboxValue placeholder="Pick topics…" summary=chips />
                            </ComboboxTrigger>
                            <ComboboxContent>
                                <CommandInput placeholder="Search topics…" />
                                <CommandList>
                                    <CommandEmpty>"No topic found."</CommandEmpty>
                                    <ComboboxItem value="Rust">"Rust"</ComboboxItem>
                                    <ComboboxItem value="WebAssembly">"WebAssembly"</ComboboxItem>
                                    <ComboboxItem value="Accessibility">"Accessibility"</ComboboxItem>
                                    <ComboboxItem value="Design systems">"Design systems"</ComboboxItem>
                                </CommandList>
                            </ComboboxContent>
                        </Combobox>
                        <span class="font-mono text-sm text-muted-foreground" data-slot="multiple-values">
                            {move || topics.get().join(", ")}
                        </span>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Custom marker"
                    description="The mark on a chosen item is a slot: `icon` replaces the check, and `indeterminate` shows the third state — `data-state` on the indicator reads `checked`, `unchecked` or `indeterminate`. Give an item `selected` and it writes nothing, so a \"Select all\" row can decide for itself what a click does while the others keep toggling."
                    code=MARKER
                >
                    <div class="flex flex-wrap items-center gap-3">
                        <Combobox values=toppings>
                            <ComboboxTrigger class="w-56">
                                <ComboboxValue placeholder="Toppings…" summary=count />
                            </ComboboxTrigger>
                            <ComboboxContent>
                                <CommandInput placeholder="Search toppings…" />
                                <CommandList>
                                    <ComboboxItem
                                        value="All"
                                        selected=all
                                        indeterminate=some
                                        on_select=toggle_all
                                    >
                                        "Select all"
                                    </ComboboxItem>
                                    {TOPPINGS
                                        .iter()
                                        .map(|topping| {
                                            view! {
                                                <ComboboxItem
                                                    value=*topping
                                                    icon=ViewFn::from(|| {
                                                        view! { <span class="size-2 rounded-full bg-primary" /> }
                                                    })
                                                >
                                                    {*topping}
                                                </ComboboxItem>
                                            }
                                        })
                                        .collect_view()}
                                </CommandList>
                            </ComboboxContent>
                        </Combobox>
                    </div>
                </DemoSection>

                <ApiReference entries=API />
            </div>
        </DocLayout>
    }
}
