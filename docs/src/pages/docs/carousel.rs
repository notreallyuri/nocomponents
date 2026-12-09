use crate::{
    components::{
        api_table::{ApiEntry, ApiReference, Prop},
        demo_section::DemoSection,
    },
    layout::doc_layout::DocLayout,
};
use leptos::prelude::*;
use nocomponents::{
    components::carousel::{
        Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious, CarouselStepSize,
    },
    utils::types::Orientation,
};

const DEFAULT: &str = r#"<Carousel class="mx-12 w-full max-w-md">
    <CarouselContent class="-ml-4">
        <CarouselItem>
            <div class="flex h-40 items-center justify-center rounded-lg border bg-muted">"1"</div>
        </CarouselItem>
        …
    </CarouselContent>
    <CarouselPrevious />
    <CarouselNext />
</Carousel>"#;

const SIZES: &str = r#"// A slide's width is its flex basis, so showing three at a time is a class,
// not an option: `basis-1/3`.
<CarouselItem class="basis-1/2 md:basis-1/3">…</CarouselItem>"#;

const VERTICAL: &str = r#"<Carousel orientation=Orientation::Vertical wrap=true class="mx-auto w-full max-w-xs">
    <CarouselContent class="-mt-4 h-56">
        <CarouselItem class="pt-4 pl-0">…</CarouselItem>
    </CarouselContent>
    <CarouselPrevious />
    <CarouselNext />
</Carousel>"#;

const STRIP: &str = r#"<Carousel step=CarouselStepSize::Page class="mx-auto w-full max-w-2xl">
    <CarouselContent class="-ml-3">
        <CarouselItem class="basis-1/3 pl-3 sm:basis-1/4 md:basis-1/5">…</CarouselItem>
    </CarouselContent>

    // The edges are attributes on the carousel, so a fade is a class on a sibling.
    <div class="pointer-events-none absolute inset-y-0 left-0 w-10 bg-linear-to-r from-background to-transparent transition-opacity group-data-at-start/carousel:opacity-0" />
    <div class="pointer-events-none absolute inset-y-0 right-0 w-10 bg-linear-to-l from-background to-transparent transition-opacity group-data-at-end/carousel:opacity-0" />

    // An arrow that shows on hover, and not at all where there is nowhere to go.
    <CarouselPrevious class="left-2 opacity-0 group-hover/carousel:opacity-100 focus-visible:opacity-100 group-data-at-start/carousel:invisible" />
    <CarouselNext class="right-2 opacity-0 group-hover/carousel:opacity-100 focus-visible:opacity-100 group-data-at-end/carousel:invisible" />
</Carousel>"#;

const EDGES: &str = r#"// On the carousel and on its content, present or absent:
//   data-at-start    scrolled to the start, to within a pixel
//   data-at-end      scrolled to the end
//   data-overflowing the slides are wider than the track (absent: nothing to scroll,
//                    and both edges are reached at once)
//
// And as signals on the context, for logic rather than styling:
let ctx = use_carousel();
ctx.at_start.get();
ctx.at_end.get();
ctx.overflowing.get();"#;

const CONTROLLED: &str = r#"{
    let index = RwSignal::new(0);

    view! {
        <Carousel index=index>…</Carousel>
        <p>{move || format!("Slide {} of 5", index.get() + 1)}</p>
    }
}"#;

const API: &[ApiEntry] = &[
    ApiEntry {
        name: "Carousel",
        description: "The carousel. Owns which slide is current and binds the arrow keys, so it can be driven without reaching for the buttons. Writes `data-at-start`, `data-at-end` and `data-overflowing` while mounted, and is the `group/carousel` that descendants can style against.",
        props: &[
            Prop {
                name: "orientation",
                ty: "Signal<Orientation>",
                default: "Horizontal",
                description: "Which way the slides run. Vertical needs a height on the content.",
            },
            Prop {
                name: "wrap",
                ty: "Signal<bool>",
                default: "false",
                description: "Whether moving past either end comes round the other side. Named `wrap` because `loop` is a Rust keyword.",
            },
            Prop {
                name: "step",
                ty: "Signal<CarouselStepSize>",
                default: "Item",
                description: "How far Previous, Next and the arrow keys move. `Item` is one slide; `Page` is what is on screen, so the first slide that is not fully visible becomes the first and a dense strip never leaves a card cut in half; `Fraction(f)` is `f` of the track's length, landing on the nearest slide start. Every step is at least one slide and stops at the ends, which Next and Previous then disable on (or wrap, with `wrap`).",
            },
            Prop {
                name: "index",
                ty: "RwSignal<usize>",
                default: "0",
                description: "The slide at the start of the track. Pass one to read the position or to jump elsewhere.",
            },
            Prop {
                name: "label",
                ty: "Signal<String>",
                default: "\"Carousel\"",
                description: "The region's accessible name. A page with two carousels should tell them apart; each slide is announced as \"n of m\" within it.",
            },
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the carousel's classes. It is the positioning context the two buttons hang off.",
            },
            Prop {
                name: "children",
                ty: "Children",
                default: "",
                description: "A content, and usually the two buttons.",
            },
        ],
    },
    ApiEntry {
        name: "CarouselContent",
        description: "The track: a real scroll container with snap points, which is why a trackpad and a touch drag work without any code. Moving to a slide is a scroll, animated by `scroll-smooth`. Carries the same `data-at-start`, `data-at-end` and `data-overflowing` as the carousel.",
        props: &[
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the track's classes; where to set a height for a vertical carousel, and the negative margin that pairs with the slides' padding.",
            },
            Prop {
                name: "children",
                ty: "Children",
                default: "",
                description: "The slides.",
            },
        ],
    },
    ApiEntry {
        name: "CarouselItem",
        description: "One slide. Full width by default; its flex basis is what decides how many are on screen at once.",
        props: &[
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the slide's classes — `basis-1/3` to show three at a time.",
            },
            Prop {
                name: "children",
                ty: "Children",
                default: "",
                description: "The slide's contents.",
            },
        ],
    },
    ApiEntry {
        name: "CarouselPrevious",
        description: "Steps back by the carousel's `step`: one slide by default. Disabled at the start unless the carousel wraps.",
        props: &[
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the button's classes; where to move it if the default overhang does not suit.",
            },
            Prop {
                name: "disabled",
                ty: "Signal<bool>",
                default: "false",
                description: "Disables it beyond the automatic end-of-track rule.",
            },
            Prop {
                name: "icon",
                ty: "Option<ViewFn>",
                default: "ChevronLeft",
                description: "The glyph, in place of the arrow (left, or up when vertical). Any view — an `Icon`, an SVG of your own; see Icons.",
            },
        ],
    },
    ApiEntry {
        name: "CarouselNext",
        description: "Steps forward by the carousel's `step`: one slide by default. Disabled at the end unless the carousel wraps.",
        props: &[
            Prop {
                name: "class",
                ty: "Signal<String>",
                default: "\"\"",
                description: "Merged over the button's classes.",
            },
            Prop {
                name: "disabled",
                ty: "Signal<bool>",
                default: "false",
                description: "Disables it beyond the automatic end-of-track rule.",
            },
            Prop {
                name: "icon",
                ty: "Option<ViewFn>",
                default: "ChevronRight",
                description: "The glyph, in place of the arrow (right, or down when vertical). Any view — an `Icon`, an SVG of your own; see Icons.",
            },
        ],
    },
    ApiEntry {
        name: "CarouselContext",
        description: "What `use_carousel()` returns inside a `CarouselRoot`, for a part of your own that needs the position. Everything is a signal or a method on one `Copy` handle.",
        props: &[
            Prop {
                name: "at_start",
                ty: "RwSignal<bool>",
                default: "true",
                description: "Scrolled to the start of the track, to within a pixel. True too when nothing overflows, and before the first measurement.",
            },
            Prop {
                name: "at_end",
                ty: "RwSignal<bool>",
                default: "false",
                description: "Scrolled to the end, to within a pixel. True too when nothing overflows. Refreshed on every scroll and whenever the track or its slides change size.",
            },
            Prop {
                name: "overflowing",
                ty: "RwSignal<bool>",
                default: "true",
                description: "Whether the slides are wider than the track at all. False means both edges are reached at once, and there is nothing to step through.",
            },
            Prop {
                name: "step",
                ty: "Signal<CarouselStepSize>",
                default: "Item",
                description: "The root's `step`.",
            },
            Prop {
                name: "index / count / last",
                ty: "RwSignal<usize> / RwSignal<usize> / RwSignal<Option<usize>>",
                default: "",
                description: "The slide at the start, how many there are, and the last one the track can bring to its start (`None` until measured).",
            },
            Prop {
                name: "prev() / next() / scroll_to(i)",
                ty: "fn",
                default: "",
                description: "Step by the carousel's `step`, or go to a slide. `can_scroll_prev()` and `can_scroll_next()` are what the buttons disable on.",
            },
        ],
    },
];

#[component]
fn Slide(label: String) -> impl IntoView {
    view! {
        <div class="flex h-40 items-center justify-center rounded-lg border bg-muted text-3xl font-semibold">
            {label}
        </div>
    }
}

#[component]
fn Card(n: usize) -> impl IntoView {
    view! {
        <div class="flex h-28 flex-col justify-between rounded-lg border bg-card p-3 text-card-foreground">
            <span class="text-xs text-muted-foreground">"Card"</span>
            <span class="text-2xl font-semibold">{n}</span>
        </div>
    }
}

#[component]
pub fn Page() -> impl IntoView {
    let index = RwSignal::new(0);

    view! {
        <DocLayout title="Carousel" description="A strip of slides you move through one at a time.">
            <div class="flex flex-col gap-8">
                <DemoSection
                    title="Default"
                    description="The track is a scroll container with snap points rather than a transform, so a trackpad, a touch drag and the buttons all end up on the same slide — and which slide is current is read back out of the scroll position rather than assumed."
                    code=DEFAULT
                >
                    <div class="flex justify-center px-12">
                        <Carousel index=index class="w-full max-w-md">
                            <CarouselContent class="-ml-4">
                                {(1..=5)
                                    .map(|n| {
                                        view! {
                                            <CarouselItem>
                                                <Slide label=n.to_string() />
                                            </CarouselItem>
                                        }
                                    })
                                    .collect_view()}
                            </CarouselContent>
                            <CarouselPrevious />
                            <CarouselNext />
                        </Carousel>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Sizes"
                    description="How many slides are on screen is a flex basis on the slide, not a prop: the track shows whatever fits."
                    code=SIZES
                >
                    <div class="flex justify-center px-12">
                        <Carousel class="w-full max-w-lg">
                            <CarouselContent class="-ml-4">
                                {(1..=7)
                                    .map(|n| {
                                        view! {
                                            <CarouselItem class="basis-1/2 md:basis-1/3">
                                                <Slide label=n.to_string() />
                                            </CarouselItem>
                                        }
                                    })
                                    .collect_view()}
                            </CarouselContent>
                            <CarouselPrevious />
                            <CarouselNext />
                        </Carousel>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Vertical, wrapping"
                    description="The same thing on its side; the track needs a height of its own. With `wrap`, the ends join up and neither button ever disables."
                    code=VERTICAL
                >
                    <div class="flex justify-center py-6">
                        <Carousel
                            orientation=Orientation::Vertical
                            wrap=true
                            class="w-full max-w-xs"
                        >
                            <CarouselContent class="-mt-4 h-56">
                                {(1..=5)
                                    .map(|n| {
                                        view! {
                                            <CarouselItem class="pt-4 pl-0">
                                                <Slide label=n.to_string() />
                                            </CarouselItem>
                                        }
                                    })
                                    .collect_view()}
                            </CarouselContent>
                            <CarouselPrevious />
                            <CarouselNext />
                        </Carousel>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Card strip"
                    description="A dense row of cards, stepped a page at a time: Next brings the first card that is not fully visible to the start, so nothing is skipped and nothing is left cut in half. The track publishes its edges as attributes, which is all the fades and the hover-only arrows are — no signal is read."
                    code=STRIP
                >
                    <div class="flex justify-center">
                        <Carousel
                            step=CarouselStepSize::Page
                            label="Card strip"
                            class="w-full max-w-2xl"
                        >
                            <CarouselContent class="-ml-3">
                                {(1..=14)
                                    .map(|n| {
                                        view! {
                                            <CarouselItem class="basis-1/3 pl-3 sm:basis-1/4 md:basis-1/5">
                                                <Card n=n />
                                            </CarouselItem>
                                        }
                                    })
                                    .collect_view()}
                            </CarouselContent>
                            <div class="pointer-events-none absolute inset-y-0 left-0 w-10 bg-linear-to-r from-background to-transparent transition-opacity group-data-at-start/carousel:opacity-0" />
                            <div class="pointer-events-none absolute inset-y-0 right-0 w-10 bg-linear-to-l from-background to-transparent transition-opacity group-data-at-end/carousel:opacity-0" />
                            <CarouselPrevious class="left-2 opacity-0 transition-opacity group-hover/carousel:opacity-100 focus-visible:opacity-100 group-data-at-start/carousel:invisible" />
                            <CarouselNext class="right-2 opacity-0 transition-opacity group-hover/carousel:opacity-100 focus-visible:opacity-100 group-data-at-end/carousel:invisible" />
                        </Carousel>
                    </div>
                </DemoSection>

                <DemoSection
                    title="Scroll edges"
                    description="Whether the track is at either end is on the carousel as `data-at-start` and `data-at-end`, within a pixel, and `data-overflowing` is absent when the slides all fit. They are present-or-absent, so Tailwind's `data-at-start:` and `group-data-at-end/carousel:` read them directly."
                    code=EDGES
                >
                    <p class="text-center text-sm text-muted-foreground">
                        "The same attributes live on the content, for a style that belongs to the track itself."
                    </p>
                </DemoSection>

                <DemoSection
                    title="Reading the position"
                    description="The index is a signal like any other — read it for a counter, write it to jump. It follows a user's own scrolling too, since it is derived from where the track actually is."
                    code=CONTROLLED
                >
                    <p class="text-center text-sm text-muted-foreground">
                        "The first carousel is on slide "
                        <span class="font-mono text-foreground">{move || index.get() + 1}</span>
                        " of 5."
                    </p>
                </DemoSection>

                <ApiReference entries=API />
            </div>
        </DocLayout>
    }
}
