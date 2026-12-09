#![cfg(all(feature = "full", feature = "ssr"))]

use hydration_context::SsrSharedContext;
use leptos::prelude::*;
use nocomponents::components::prelude::*;
use nocomponents::utils::theme::{ThemeCookies, ThemeProvider, ThemeScript};
use std::sync::Arc;

fn ssr_render<V: IntoView>(f: impl FnOnce() -> V) -> (String, Owner) {
    let owner = Owner::new_root(Some(Arc::new(SsrSharedContext::new())));
    let html = owner.with(|| f().into_view().to_html());
    (html, owner)
}

#[test]
fn theme_and_sidebar_render_without_panicking_under_ssr() {
    let (html, _owner) = ssr_render(|| {
        let cookies = ThemeCookies::from_cookie_header(
            "ui-theme=dark; ui-color-theme=catppuccin; ui-radius=0.5rem",
        );
        view! {
            <ThemeScript default_theme=cookies.theme default_color=cookies.color.clone() />
            <ThemeProvider
                default_theme=cookies.theme
                default_color=cookies.color
                default_radius=cookies.radius
                cookie=true
            >
                <SidebarProvider>
                    <Sidebar>
                        <SidebarContent>
                            <SidebarMenu>
                                <SidebarMenuItem>
                                    <SidebarMenuButton>"Home"</SidebarMenuButton>
                                </SidebarMenuItem>
                            </SidebarMenu>
                        </SidebarContent>
                    </Sidebar>
                    <SidebarInset>
                        <SidebarTrigger />
                        <p>"Content"</p>
                    </SidebarInset>
                </SidebarProvider>
            </ThemeProvider>
        }
    });

    assert!(html.contains("<script"));
    assert!(html.contains("data-slot=\"sidebar\""));
    assert!(html.contains("data-state=\"expanded\""));
}

#[component]
fn SeededToast() -> impl IntoView {
    use_toast().toast("Saved");
    ()
}

#[test]
fn interactive_components_render_without_panicking_under_ssr() {
    let (html, _owner) = ssr_render(|| {
        view! {
            <ToastProvider>
                <SeededToast />
                <Dialog default_open=true>
                    <DialogTrigger>"Open"</DialogTrigger>
                    <DialogPortal>
                        <DialogTitle>"Title"</DialogTitle>
                        <DialogDescription>"Desc"</DialogDescription>
                    </DialogPortal>
                </Dialog>
                <Popover default_open=true>
                    <PopoverTrigger>"Pop"</PopoverTrigger>
                    <PopoverContent>"Popover body"</PopoverContent>
                </Popover>
                <Select default_value="one">
                    <SelectTrigger>
                        <SelectValue placeholder="Pick" />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem value="one">"One"</SelectItem>
                    </SelectContent>
                </Select>
                <Tabs default_value="t1">
                    <TabsList>
                        <TabsTrigger value="t1">"Tab 1"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="t1">"Panel 1"</TabsContent>
                </Tabs>
                <Accordion>
                    <AccordionItem value="a1">
                        <AccordionTrigger>"Q"</AccordionTrigger>
                        <AccordionContent>"A"</AccordionContent>
                    </AccordionItem>
                </Accordion>
                <Field>
                    <FieldLabel>"Email"</FieldLabel>
                    <Input />
                    <FieldDescription>"Your email"</FieldDescription>
                    <FieldError>"Required"</FieldError>
                </Field>
                <Calendar locale="pt-BR" />
                <Carousel>
                    <CarouselContent>
                        <CarouselItem>"Slide 1"</CarouselItem>
                    </CarouselContent>
                </Carousel>
                <ScrollArea>"Scrollable"</ScrollArea>
                <Slider default_value=vec![50.0] />
                <Button render=Callback::new(|r: StyledRender| {
                    view! { <a node_ref=r.node_ref class=r.class>"Link"</a> }.into_any()
                }) />
                <FloatingMenu>
                    <FloatingMenuHandle />
                    <FloatingMenuItem label="Item" />
                </FloatingMenu>
                <Dropzone on_files=Callback::new(|_| {})>"Drop"</Dropzone>
                <VideoPlayer>
                    <VideoPlayerVideo src="movie.mp4" />
                </VideoPlayer>
                <Sortable on_move=Callback::new(|_| {})>
                    <SortableItem value="x">"X"</SortableItem>
                </Sortable>
                <SortableWindow
                    count=Signal::derive(|| 1usize)
                    row_height=40.0
                    key=Callback::new(|i: usize| i.to_string())
                    row=Callback::new(|i: usize| view! { <div>{i}</div> }.into_any())
                    on_move=Callback::new(|_| {})
                />
                <Tooltip>
                    <TooltipTrigger>"Tip"</TooltipTrigger>
                    <TooltipContent>"Helpful"</TooltipContent>
                </Tooltip>
                <HoverCard>
                    <HoverCardTrigger>"Hover"</HoverCardTrigger>
                    <HoverCardContent>"Details"</HoverCardContent>
                </HoverCard>
                <DropdownMenu>
                    <DropdownMenuTrigger>"Menu"</DropdownMenuTrigger>
                    <DropdownMenuPortal>
                        <DropdownMenuContent>
                            <DropdownMenuItem>"Action"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenuPortal>
                </DropdownMenu>
                <ContextMenu>
                    <ContextMenuTrigger>"Right click"</ContextMenuTrigger>
                    <ContextMenuPortal>
                        <ContextMenuContent>
                            <ContextMenuItem>"Copy"</ContextMenuItem>
                        </ContextMenuContent>
                    </ContextMenuPortal>
                </ContextMenu>
                <Combobox>
                    <ComboboxTrigger>"Choose"</ComboboxTrigger>
                    <ComboboxContent>
                        <ComboboxItem value="a">"Alpha"</ComboboxItem>
                    </ComboboxContent>
                </Combobox>
                <CommandDialog>
                    <CommandInput />
                    <CommandList>
                        <CommandItem value="run">"Run"</CommandItem>
                    </CommandList>
                </CommandDialog>
                <Menubar>
                    <MenubarMenu value="file">
                        <MenubarTrigger>"File"</MenubarTrigger>
                        <MenubarPortal>
                            <MenubarContent>
                                <MenubarItem>"New"</MenubarItem>
                            </MenubarContent>
                        </MenubarPortal>
                    </MenubarMenu>
                </Menubar>
                <NavigationMenu>
                    <NavigationMenuList>
                        <NavigationMenuItem value="docs">
                            <NavigationMenuTrigger>"Docs"</NavigationMenuTrigger>
                            <NavigationMenuContent>"Guide"</NavigationMenuContent>
                        </NavigationMenuItem>
                    </NavigationMenuList>
                </NavigationMenu>
                <DatePicker />
                <ColorPicker />
                <KanbanBoard on_move=Callback::new(|_| {})>
                    <KanbanColumn id="todo">
                        <KanbanColumnHeader>"Todo"</KanbanColumnHeader>
                        <KanbanCard id="1">"Task"</KanbanCard>
                    </KanbanColumn>
                </KanbanBoard>
                <Tree>
                    <TreeItem default_open=true>
                        <TreeRow>"Root"</TreeRow>
                        <TreeGroup>
                            <TreeItem>
                                <TreeRow>"Leaf"</TreeRow>
                            </TreeItem>
                        </TreeGroup>
                    </TreeItem>
                </Tree>
                <ImageCropper src="/img.png" />
                <ResizableGroup>
                    <ResizablePanel>"Left"</ResizablePanel>
                    <ResizableHandle index=0 with_handle=true />
                    <ResizablePanel>"Right"</ResizablePanel>
                </ResizableGroup>
                <DataTable
                    rows=Signal::derive(|| vec!["row1".to_string()])
                    columns=Signal::derive(|| {
                        vec![DataTableColumn::new(
                            "name",
                            "Name",
                            Callback::new(|row: String| view! { <span>{row}</span> }.into_any()),
                        )]
                    })
                />
                <InputOtp length=4>
                    <InputOtpGroup>
                        <InputOtpSlot index=0 />
                    </InputOtpGroup>
                </InputOtp>
                <Checkbox />
                <RadioGroup>
                    <RadioGroupItem value="a" />
                </RadioGroup>
                <Switch />
                <Toggle>"Bold"</Toggle>
                <ToggleGroup>
                    <ToggleGroupItem value="left">"L"</ToggleGroupItem>
                </ToggleGroup>
                <AlertDialog>
                    <AlertDialogTrigger>"Delete"</AlertDialogTrigger>
                    <AlertDialogPortal>
                        <AlertDialogTitle>"Confirm"</AlertDialogTitle>
                        <AlertDialogDescription>"Are you sure?"</AlertDialogDescription>
                    </AlertDialogPortal>
                </AlertDialog>
                <Sheet>
                    <SheetTrigger>"Open sheet"</SheetTrigger>
                    <SheetContent>
                        <SheetTitle>"Sheet"</SheetTitle>
                        <SheetDescription>"Body"</SheetDescription>
                    </SheetContent>
                </Sheet>
                <Drawer>
                    <DrawerTrigger>"Open drawer"</DrawerTrigger>
                    <DrawerContent>
                        <DrawerTitle>"Drawer"</DrawerTitle>
                        <DrawerDescription>"Body"</DrawerDescription>
                    </DrawerContent>
                </Drawer>
            </ToastProvider>
        }
    });

    assert!(html.contains("data-slot=\"field\""));
    assert!(html.contains("data-slot=\"calendar\""));
    assert!(html.contains("data-slot=\"video-player\""));
}

#[test]
fn ids_are_scoped_per_request_and_deterministic_across_threads() {
    let build = || {
        ssr_render(|| {
            view! {
                <Field>
                    <FieldLabel>"Name"</FieldLabel>
                    <Input />
                    <FieldDescription>"Help"</FieldDescription>
                </Field>
                <Tabs default_value="a">
                    <TabsList>
                        <TabsTrigger value="a">"A"</TabsTrigger>
                    </TabsList>
                    <TabsContent value="a">"Body"</TabsContent>
                </Tabs>
                <Accordion>
                    <AccordionItem value="item">
                        <AccordionTrigger>"Toggle"</AccordionTrigger>
                        <AccordionContent>"Hidden"</AccordionContent>
                    </AccordionItem>
                </Accordion>
                <Dialog>
                    <DialogTrigger>"Open"</DialogTrigger>
                    <DialogPortal>
                        <DialogTitle>"Title"</DialogTitle>
                    </DialogPortal>
                </Dialog>
            }
        })
    };

    let (first_html, first_owner) = build();
    let (second_html, second_owner) = build();
    assert_eq!(first_html, second_html);

    let thread_html = std::thread::spawn(move || {
        let (html, _owner) = build();
        html
    })
    .join()
    .expect("SSR render thread panicked");

    assert_eq!(first_html, thread_html);

    // Dropping SSR owners on a different worker thread must not panic on SendWrapper fields.
    std::thread::spawn(move || {
        drop(first_owner);
        drop(second_owner);
    })
    .join()
    .expect("cross-thread owner drop panicked");
}

#[test]
fn owners_with_local_browser_handles_drop_safely_on_another_thread() {
    let (_html, owner) = ssr_render(|| {
        view! {
            <Dialog default_open=true>
                <DialogPortal>"Hi"</DialogPortal>
            </Dialog>
            <Carousel>
                <CarouselContent>
                    <CarouselItem>"1"</CarouselItem>
                </CarouselContent>
            </Carousel>
            <ScrollArea>"S"</ScrollArea>
            <Slider default_value=vec![10.0] />
            <Button render=Callback::new(|r: StyledRender| {
                view! { <a node_ref=r.node_ref class=r.class>"Link"</a> }.into_any()
            }) />
            <VideoPlayer>
                <VideoPlayerVideo src="a.mp4" />
            </VideoPlayer>
            <Sortable on_move=Callback::new(|_| {})>
                <SortableItem value="1">"1"</SortableItem>
            </Sortable>
            <SortableWindow
                count=Signal::derive(|| 1usize)
                row_height=40.0
                key=Callback::new(|i: usize| i.to_string())
                row=Callback::new(|i: usize| view! { <div>{i}</div> }.into_any())
                on_move=Callback::new(|_| {})
            />
            <Input />
        }
    });

    std::thread::spawn(move || drop(owner))
        .join()
        .expect("cross-thread owner drop panicked");
}

#[test]
fn native_select_option_renders_an_explicit_empty_value() {
    use nocomponents::primitives::native_select::{NativeSelectOptionRoot, NativeSelectRoot};

    let (html, _owner) = ssr_render(|| {
        view! {
            <NativeSelectRoot>
                <NativeSelectOptionRoot value="">"Server default"</NativeSelectOptionRoot>
                <NativeSelectOptionRoot value="qwen3:8b">"qwen3:8b"</NativeSelectOptionRoot>
                <NativeSelectOptionRoot>"Text only"</NativeSelectOptionRoot>
            </NativeSelectRoot>
            <NativeSelect>
                <NativeSelectOption value="">"Styled default"</NativeSelectOption>
                <NativeSelectOption>"Styled text only"</NativeSelectOption>
            </NativeSelect>
        }
    });

    let option = |text: &str| {
        let end = html.find(text).expect("option rendered");
        let start = html[..end].rfind("<option").expect("an <option> before it");
        html[start..end].to_string()
    };
    assert!(option("Server default").contains("value=\"\""), "{html}");
    assert!(option(">qwen3:8b").contains("value=\"qwen3:8b\""), "{html}");
    assert!(!option("Text only").contains("value="), "{html}");
    assert!(option("Styled default").contains("value=\"\""), "{html}");
    assert!(!option("Styled text only").contains("value="), "{html}");
}
