//! Integration tests exercise native semantics and bounded public APIs.
use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(NativeForms)]
fn native_forms() -> Html {
    html! { <>
        <Checkbox id="accept" name="accept" checked=true required=true color={Color::Success} />
        <Radio name="language" value="rust" checked=true size={Size::Small} />
        <Toggle aria_label="Automatic builds" disabled=true />
        <Select id="language" name="language" required=true color={Color::Primary}><option value="rust">{"Rust"}</option></Select>
        <Textarea id="notes" value="Notes" rows={5} maxlength={40usize} readonly=true />
        <FileInput name="files" accept=".txt" multiple=true required=true />
        <Range value={42.0} min={10.0} max={50.0} step={2.0} aria_label="Volume" />
        <Otp length={4usize} required=true aria_label="Login code" />
    </> }
}
#[tokio::test]
async fn form_controls_render_real_elements_and_constraints() {
    let html = yew::ServerRenderer::<NativeForms>::new()
        .hydratable(false)
        .render()
        .await;
    for text in [
        "type=\"checkbox\"",
        "type=\"radio\"",
        "type=\"file\"",
        "type=\"range\"",
        "checkbox-success",
        "radio-sm",
        "select-primary",
        "<textarea",
        "rows=\"5\"",
        "maxlength=\"40\"",
        "readonly",
        "accept=\".txt\"",
        "multiple",
        "autocomplete=\"one-time-code\"",
        "inputmode=\"numeric\"",
        "pattern=\"[0-9]{4}\"",
        "min=\"10\"",
        "max=\"50\"",
        "step=\"2\"",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
    assert!(!html.contains("r#ype"));
}

#[function_component(Disclosure)]
fn disclosure() -> Html {
    html! { <>
        <Collapse style={CollapseStyle::Plus}><CollapseTitle>{"Question"}</CollapseTitle><CollapseContent>{"Answer"}</CollapseContent></Collapse>
        <Dropdown><DropdownTrigger>{"Actions"}</DropdownTrigger><DropdownContent><li><a href="/guide">{"Guide"}</a></li></DropdownContent></Dropdown>
        <Accordion name="faq" title="First question" checked=true><p>{"First answer"}</p></Accordion>
        <Accordion name="faq" title="Second question"><p>{"Second answer"}</p></Accordion>
    </> }
}
#[tokio::test]
async fn disclosure_uses_native_details_summary_and_grouped_radios() {
    let html = yew::ServerRenderer::<Disclosure>::new()
        .hydratable(false)
        .render()
        .await;
    assert_eq!(html.matches("<details").count(), 2);
    assert_eq!(html.matches("<summary").count(), 2);
    assert_eq!(html.matches("name=\"faq\"").count(), 2);
    assert!(html.contains("collapse-plus"));
    assert!(html.contains("href=\"/guide\""));
}

#[function_component(SemanticContent)]
fn semantic_content() -> Html {
    html! { <>
        <Table id="builds" class="custom-table" variants={vec![TableVariant::Zebra]}><caption>{"Builds"}</caption><tbody><tr><th scope="row">{"Docs"}</th><td>{"Passing"}</td></tr></tbody></Table>
        <Fieldset disabled=true><FieldsetLegend>{"Account"}</FieldsetLegend><TextInput aria_label="Name" /></Fieldset>
        <Link href="https://fuzzycloud.in/" new_tab=true>{"Fuzzy Cloud"}</Link>
        <Breadcrumbs aria_label="Breadcrumb"><ul><li>{"Home"}</li></ul></Breadcrumbs>
        <Status color={Color::Success} label="Online" />
        <Loading label="Preparing document" />
    </> }
}
#[tokio::test]
async fn structural_wrappers_preserve_semantic_tags_attributes_and_accessible_names() {
    let html = yew::ServerRenderer::<SemanticContent>::new()
        .hydratable(false)
        .render()
        .await;
    for text in [
        "<table",
        "table-zebra",
        "custom-table",
        "id=\"builds\"",
        "<fieldset",
        "disabled",
        "<legend",
        "<nav",
        "aria-label=\"Breadcrumb\"",
        "href=\"https://fuzzycloud.in/\"",
        "target=\"_blank\"",
        "rel=\"noopener noreferrer\"",
        "role=\"img\"",
        "aria-label=\"Online\"",
        "role=\"status\"",
        "Preparing document",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
}

#[function_component(BoundedValues)]
fn bounded_values() -> Html {
    html! { <>
        <Progress value={f64::NAN} max={0.0} aria_label="Invalid progress" />
        <RadialProgress value={150.0} aria_label="Completion" />
        <Countdown value={1000} />
        <Otp length={99usize} />
        <Pagination page={0usize} total_pages={0usize} />
        <Rating name="display" value={0.0} max={255u8} readonly=true />
    </> }
}
#[tokio::test]
async fn invalid_and_out_of_range_values_normalize_consistently() {
    let html = yew::ServerRenderer::<BoundedValues>::new()
        .hydratable(false)
        .render()
        .await;
    for text in [
        "value=\"0\"",
        "max=\"100\"",
        "aria-valuenow=\"100\"",
        "--value:100;",
        "--value:999;",
        "maxlength=\"6\"",
        "pattern=\"[0-9]{6}\"",
        "Page 1",
        "0 out of 10",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
    assert!(!html.contains("NaN"));
    assert!(!html.contains("Infinity"));
}

#[function_component(LargePagination)]
fn large_pagination() -> Html {
    html! { <Pagination page={500_000usize} total_pages={1_000_000usize} /> }
}
#[tokio::test]
async fn pagination_stays_bounded_for_large_page_counts() {
    let html = yew::ServerRenderer::<LargePagination>::new()
        .hydratable(false)
        .render()
        .await;
    assert_eq!(html.matches("<button").count(), 7);
    assert!(html.contains("aria-current=\"page\""));
    assert!(html.contains("Page 500000"));
    assert!(html.contains("Page 1000000"));
}

#[function_component(ManagedTabs)]
fn managed_tabs() -> Html {
    html! { <TabSet id="project" items={vec![TabItem {label:"Disabled".into(), content:html!{"Unavailable"},disabled:true}, TabItem::new("Overview",html!{"Overview content"}), TabItem::new("Settings",html!{"Settings content"})]} /> }
}
#[tokio::test]
async fn managed_tabs_skip_disabled_selection_and_link_panels() {
    let html = yew::ServerRenderer::<ManagedTabs>::new()
        .hydratable(false)
        .render()
        .await;
    for text in [
        "role=\"tablist\"",
        "role=\"tabpanel\"",
        "aria-controls=\"project-panel-1\"",
        "aria-labelledby=\"project-tab-1\"",
        "aria-selected=\"true\"",
        "tabindex=\"0\"",
        "disabled",
        "hidden",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
}

#[function_component(NativeDialog)]
fn native_dialog() -> Html {
    html! { <Modal labelledby="title" describedby="description"><ModalBox><h3 id="title">{"Publish"}</h3><p id="description">{"Confirm changes"}</p><ModalAction><form method="dialog"><Button button_type={ButtonType::Submit} text="Close" /></form></ModalAction></ModalBox><ModalBackdrop /></Modal> }
}
#[tokio::test]
async fn modal_uses_native_dialog_and_dialog_forms() {
    let html = yew::ServerRenderer::<NativeDialog>::new()
        .hydratable(false)
        .render()
        .await;
    assert!(html.starts_with("<dialog"));
    assert!(html.contains("aria-labelledby=\"title\""));
    assert!(html.contains("aria-describedby=\"description\""));
    assert_eq!(html.matches("method=\"dialog\"").count(), 2);
    assert!(!html.contains("modal-open"));
}

#[function_component(ClosedDrawer)]
fn closed_drawer() -> Html {
    html! { <Drawer id="workspace"><DrawerContent><DrawerTrigger>{"Open"}</DrawerTrigger></DrawerContent><DrawerSide><div><DrawerClose /></div></DrawerSide></Drawer> }
}
#[tokio::test]
async fn closed_drawer_is_inert_and_trigger_links_to_the_panel() {
    let html = yew::ServerRenderer::<ClosedDrawer>::new()
        .hydratable(false)
        .render()
        .await;
    for text in [
        "aria-expanded=\"false\"",
        "aria-controls=\"workspace-panel\"",
        "id=\"workspace-panel\"",
        "inert",
        "aria-hidden=\"true\"",
        "drawer-toggle",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
}

#[function_component(VisualComposition)]
fn visual_composition() -> Html {
    html! { <>
        <Hover3d><div>{"Artwork"}</div></Hover3d>
        <Calendar value="2026-12-13" min="2026-01-01" max="2027-12-31" />
        <Megamenu><MegamenuTrigger target="products">{"Products"}</MegamenuTrigger><MegamenuIndicator /></Megamenu>
        <MegamenuContent id="products"><p>{"Product list"}</p></MegamenuContent>
    </> }
}
#[tokio::test]
async fn visual_and_adapter_wrappers_generate_required_structure() {
    let html = yew::ServerRenderer::<VisualComposition>::new()
        .hydratable(false)
        .render()
        .await;
    assert_eq!(html.matches("aria-hidden=\"true\"").count(), 8);
    for text in [
        "<calendar-date",
        "<calendar-month",
        "class=\"cally\"",
        "min=\"2026-01-01\"",
        "popovertarget=\"products\"",
        "popover=\"auto\"",
        "megamenu-active",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
}
