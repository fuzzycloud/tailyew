use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Overview)]
pub fn overview() -> Html {
    html! { <article>
        <header class="overview-heading"><span class="version">{"Yew 0.23 / DaisyUI 5.8.3"}</span><h1>{"A little less CSS.\nA lot more Rust."}</h1><p>{"DaisyUI components, expressed as typed Yew building blocks. Explore native controls, compose your interface, and take the compiled examples into your own Rust application."}</p><a class="btn btn-primary" href="#/components">{"Explore all components"}</a><a class="btn btn-ghost" href="#/getting-started">{"Installation guide"}</a></header>
        <div class="overview-sample"><div><span class="sample-caption">{"From props to pixels"}</span><h2>{"The API is the example."}</h2><p>{"Choose a color. Add your content. Keep native browser behavior."}</p></div><div class="sample-components"><Badge color={Color::Success} style={BadgeStyle::Soft}>{"68 component families"}</Badge><a href="#/daisyui/button" class="btn btn-primary">{"Build something"}</a><TextInput aria_label="Example project name" placeholder="Your next project" /></div><pre><code>{r#"use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Example)]
fn example() -> Html {
    html! {
        <Button color={ButtonBrandColors::Primary}>
            {"Build something"}
        </Button>
    }
}"#}</code></pre></div>
        <section class="component-index"><h2>{"68 families. One Rust toolbox."}</h2><p>{"Forms, actions, navigation, feedback, data display, layout, and mockups. Every catalog entry includes a live preview, its compiled source, and API guidance."}</p><div class="component-links">{for [("button","Button","Actions, loading, and native form behavior"),("modal","Modal","Native dialog focus and dismissal"),("tab","Tabs","Arrow keys, linked panels, and managed selection"),("calendar","Calendar","A locally bundled Cally calendar"),("range","Range","Keyboard-operable native sliders"),("table","Table","Semantic tabular content and typed variants")].into_iter().map(|(slug,title,desc)|html!{<a href={format!("#/daisyui/{slug}")}><h3>{title}<span aria-hidden="true">{"↗"}</span></h3><p>{desc}</p></a>})}</div><a class="btn btn-outline mt-5" href="#/components">{"Browse the full catalog"}</a></section>
        <section class="support-note"><h2>{"Built in the open"}</h2><p>{"TailYew is maintained by "}<a class="link" href="https://fuzzycloud.in/">{"Fuzzy Cloud"}</a>{" and "}<a class="link" href="https://kunjan.in/">{"Kunjan Dalal"}</a>{". The project brings DaisyUI’s visual vocabulary to Rust without replacing the browser’s native controls."}</p><a class="link" href="colophon/">{"Read the story behind TailYew"}</a></section>
    </article> }
}

#[function_component(GettingStarted)]
pub fn getting_started() -> Html {
    html! {
        <article><header class="page-heading"><h1>{"Getting started"}</h1><p>{"Run the docs locally, or add the wrappers to your own Yew application."}</p></header>
            <section class="guide"><h2>{"Run this workspace"}</h2><p>{"Use stable Rust, the WebAssembly target, Trunk, and Node.js 20 or newer."}</p><pre><code>{"rustup target add wasm32-unknown-unknown
cargo install trunk --locked
npm ci
npm run dev:demo"}</code></pre><p>{"Open http://localhost:8000. The CSS watcher and Trunk rebuild as you edit."}</p>
            <h2>{"Add the Rust crate"}</h2><p>{"The crate is not published yet. From a sibling application, use a local path to your checkout."}</p><pre><code>{"[dependencies]
yew = { version = \"0.23\", features = [\"csr\"] }
daisyui = { path = \"../tailyew/daisyui\" }"}</code></pre>
            <p>{"For typed input event targets, also add web-sys with the HtmlInputElement feature to your Rust dependencies."}</p>
            <h2>{"Generate the CSS"}</h2><p>{"Install Tailwind CSS 4, its CLI, and DaisyUI 5. Explicitly scan both your app and the wrapper source; Rust enum mappings must be included."}</p><pre><code>{"npm install -D tailwindcss@^4 @tailwindcss/cli@^4 daisyui@^5

/* styles/input.css (paths are relative to this file) */
@import \"tailwindcss\";
@source \"../src\";
@source \"../../tailyew/daisyui/src\";
@plugin \"daisyui\";"}</code></pre><p>{"Compile the stylesheet with the Tailwind CLI and include it in your Trunk HTML. This workspace already configures the complete pipeline."}</p>
            <h2>{"Build and verify"}</h2><pre><code>{"cargo fmt --all --check
cargo test --workspace
cargo check --workspace --target wasm32-unknown-unknown
npm run build:demo"}</code></pre><p>{"The production site is generated in docs/. Hash routes work on GitHub Pages without a server fallback."}</p>
            <h2>{"Preview the production build"}</h2><p>{"Use miniserve, a Rust static file server, to preview the built site at http://localhost:8000."}</p><pre><code>{"cargo install miniserve --locked\nnpm run preview:demo"}</code></pre><p>{"The preview serves the existing build. Use npm run dev:demo for development with automatic rebuilds."}</p></section>
        </article>
    }
}
