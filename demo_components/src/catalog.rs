//! One registry drives navigation, searchable index, previews, and source examples.
use yew::prelude::*;

pub type PropDoc = (&'static str, &'static str, &'static str);
pub type PartProps = (&'static str, &'static [PropDoc]);

pub struct ComponentDoc {
    pub slug: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub notes: &'static str,
    pub source: &'static str,
    pub module: &'static str,
    pub parts: &'static [&'static str],
    pub props: &'static [PropDoc],
    pub part_props: &'static [PartProps],
    pub variants: &'static [(&'static str, &'static str)],
}
#[path = "catalog_data.rs"]
mod data;
pub use data::COMPONENTS;
pub const CATEGORIES: &[&str] = &[
    "Actions",
    "Forms",
    "Navigation",
    "Feedback",
    "Data display",
    "Layout",
    "Mockups",
];

pub fn canonical_slug(slug: &str) -> &str {
    match slug {
        "text_input" => "input",
        "nav" => "navbar",
        "step" => "steps",
        "tabs" => "tab",
        "stats" => "stat",
        _ => slug,
    }
}
pub fn find_component(slug: &str) -> Option<&'static ComponentDoc> {
    COMPONENTS
        .iter()
        .find(|doc| doc.slug == canonical_slug(slug))
}
fn matches(doc: &ComponentDoc, query: &str) -> bool {
    query.trim().is_empty()
        || format!("{} {} {} {}", doc.name, doc.slug, doc.category, doc.summary)
            .to_lowercase()
            .contains(&query.trim().to_lowercase())
}

#[derive(Properties, PartialEq)]
pub struct NavigationProps {
    pub path: AttrValue,
}
#[function_component(CatalogNavigation)]
pub fn catalog_navigation(props: &NavigationProps) -> Html {
    let query = use_state(String::new);
    let expanded = use_state(|| false);
    let toggle = {
        let expanded = expanded.clone();
        Callback::from(move |_| expanded.set(!*expanded))
    };
    let oninput = {
        let query = query.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                query.set(input.value());
            }
        })
    };
    let current = canonical_slug(props.path.rsplit('/').next().unwrap_or(""));
    html! { <div class={classes!("catalog-sidebar", (*expanded).then_some("is-open"))}>
        <button type="button" class="catalog-toggle btn btn-ghost btn-sm" aria-expanded={(*expanded).to_string()} aria-controls="catalog-navigation" onclick={toggle}>{format!("Browse {} components", COMPONENTS.len())}</button>
        <nav id="catalog-navigation" aria-label="Documentation">
            <a href="#/" aria-current={(props.path == "/").then_some("page")}>{"Overview"}</a>
            <a href="#/getting-started" aria-current={(props.path == "/getting-started").then_some("page")}>{"Getting started"}</a>
            <a href="#/components" aria-current={(props.path == "/components").then_some("page")}>{"All components"}</a>
            <label class="nav-search"><span class="sr-only">{"Find a component"}</span><input type="search" placeholder="Find a component…" value={(*query).clone()} {oninput} /></label>
            {for CATEGORIES.iter().map(|category| {
                let docs: Vec<_> = COMPONENTS.iter().filter(|doc| doc.category == *category && matches(doc, &query)).collect();
                if docs.is_empty() { return Html::default(); }
                html! { <section><h2>{category}</h2>{for docs.iter().map(|doc| html! {
                    <a href={format!("#/daisyui/{}", doc.slug)} aria-current={(current == doc.slug).then_some("page")}>{doc.name}</a>
                })}</section> }
            })}
            {if !COMPONENTS.iter().any(|doc| matches(doc, &query)) {html!{<p class="nav-empty">{"No matching components."}</p>}} else {Html::default()}}
            <h2>{"Project"}</h2><a href="colophon/">{"About / Colophon"}</a><a href="#/heroicons/outlined">{"Heroicons"}<span class="experimental">{"Experimental"}</span></a>
        </nav>
    </div> }
}

#[function_component(CatalogIndex)]
pub fn catalog_index() -> Html {
    let query = use_state(String::new);
    let oninput = {
        let query = query.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                query.set(input.value());
            }
        })
    };
    let count = COMPONENTS.iter().filter(|doc| matches(doc, &query)).count();
    html! { <article><header class="page-heading"><h1>{"Component catalog"}</h1><p>{format!("{} DaisyUI 5.8.3 component families, expressed as native controls and composable Rust elements.", COMPONENTS.len())}</p></header>
        <label class="catalog-search"><span>{"Search components"}</span><input type="search" class="input w-full" placeholder="Try modal, range, or navigation" value={(*query).clone()} {oninput} /></label>
        <p class="catalog-result" role="status">{format!("{count} components")}</p>
        {for CATEGORIES.iter().map(|category| html!{<section class="catalog-category"><h2>{category}</h2><div class="component-links">{for COMPONENTS.iter().filter(|doc| doc.category == *category && matches(doc, &query)).map(|doc| html!{
            <a href={format!("#/daisyui/{}",doc.slug)}><h3>{doc.name}<span aria-hidden="true">{"↗"}</span></h3><p>{doc.summary}</p></a>
        })}</div></section>})}
        {if count == 0 {html!{<p>{"No components match. Try another search."}</p>}} else {Html::default()}}
    </article> }
}

#[derive(Properties, PartialEq)]
pub struct ComponentPageProps {
    pub slug: AttrValue,
}
#[function_component(ComponentPage)]
pub fn component_page(props: &ComponentPageProps) -> Html {
    let Some(doc) = find_component(&props.slug) else {
        return html! {<article class="page-heading"><h1>{"Component not found"}</h1><a href="#/components">{"Browse all components"}</a></article>};
    };
    html! { <article>
        <header class="page-heading"><span class="version">{doc.category}</span><h1>{doc.name}</h1><p>{doc.summary}</p></header>
        <section class="example"><div class="example-heading"><h2>{"Live example"}</h2><p>{"Interact with the preview, then use the compiled Rust example below."}</p></div>
            <div class={classes!("preview", "catalog-preview", format!("preview-{}",doc.slug))}>{data::preview(doc.slug)}</div>
            <details class="source" open=true><summary>{"Yew source (compiled with this demo)"}</summary><pre><code>{doc.source}</code></pre></details>
        </section>
        <section class="component-notes"><h2>{"Behavior and composition"}</h2><p>{doc.notes}</p><p>{"Available elements: "}<code>{doc.parts.join(", ")}</code></p>
            <p><a class="link" href={format!("https://github.com/fuzzycloud/tailyew/blob/main/daisyui/src/{}.rs",doc.module)}>{"Rust component API"}</a>{" · "}<a class="link" href={format!("https://daisyui.com/components/{}/",doc.slug)}>{"DaisyUI reference"}</a></p>
        </section>
        <section class="api"><h2>{"Props reference"}</h2><p>{"Import from "}<code>{"daisyui::prelude::*"}</code>{". Native controls use Color and Size where supported. Composition wrappers use their own typed variants enum and accept class for utilities."}</p>
            <div class="table-scroll"><table class="table"><caption class="sr-only">{format!("{} props",doc.name)}</caption><thead><tr><th scope="col">{"Prop"}</th><th scope="col">{"Type"}</th><th scope="col">{"Default"}</th></tr></thead><tbody>{for doc.props.iter().map(|(name,ty,default)|html!{<tr><th scope="row"><code>{name}</code></th><td><code>{ty}</code></td><td><code>{default}</code></td></tr>})}</tbody></table></div>
        </section>
        {for doc.part_props.iter().map(|(name, rows)| html! { <section class="api"><h3>{name}</h3><div class="table-scroll"><table class="table"><caption class="sr-only">{format!("{name} properties")}</caption><thead><tr><th scope="col">{"Prop"}</th><th scope="col">{"Type"}</th><th scope="col">{"Default"}</th></tr></thead><tbody>{for rows.iter().map(|(name,ty,default)|html!{<tr><th scope="row"><code>{name}</code></th><td><code>{ty}</code></td><td><code>{default}</code></td></tr>})}</tbody></table></div></section> })}
        {if !doc.variants.is_empty() {html!{<section class="api"><h2>{"Typed variants"}</h2><p>{"Use the enum belonging to the element being styled. The source example shows how variants compose."}</p><div class="variant-list">{for doc.variants.iter().map(|(name,class)|html!{<div><code>{name}</code><code>{class}</code></div>})}</div></section>}} else {Html::default()}}
        <nav class="component-page-footer" aria-label="Component resources"><a href="#/components">{"All components"}</a><a href="colophon/">{"Meet the maintainers"}</a></nav>
    </article> }
}
