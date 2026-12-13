//! Interactive documentation for the supported component set.
use daisyui::prelude::*;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ExampleProps {
    pub title: AttrValue,
    pub description: AttrValue,
    pub code: AttrValue,
    pub children: Children,
}
#[function_component(Example)]
fn example(props: &ExampleProps) -> Html {
    html! {
        <section class="example">
            <div class="example-heading"><h3>{props.title.clone()}</h3><p>{props.description.clone()}</p></div>
            <div class="preview">{for props.children.iter()}</div>
            <details class="source" open=true>
                <summary>{"Yew source"}</summary>
                <pre><code>{props.code.clone()}</code></pre>
            </details>
        </section>
    }
}
#[derive(Properties, PartialEq)]
pub struct PageProps {
    pub title: AttrValue,
    pub description: AttrValue,
    pub children: Children,
}
#[function_component(Page)]
fn page(props: &PageProps) -> Html {
    html! { <article><header class="page-heading"><Badge color={Color::Success} style={BadgeStyle::Soft}>{"Supported"}</Badge><h1>{props.title.clone()}</h1><p>{props.description.clone()}</p></header>{for props.children.iter()}</article> }
}
#[derive(Properties, PartialEq)]
pub struct ApiProps {
    pub rows: Vec<(&'static str, &'static str, &'static str)>,
}
#[function_component(Api)]
fn api(props: &ApiProps) -> Html {
    html! { <section class="api"><h2>{"Props reference"}</h2><p>{"Import components and variants with "}<code>{"use daisyui::prelude::*;"}</code></p><div class="table-scroll"><table class="table"><caption class="sr-only">{"Component properties, types and defaults"}</caption><thead><tr><th scope="col">{"Prop"}</th><th scope="col">{"Type / default"}</th><th scope="col">{"Behavior"}</th></tr></thead><tbody>{for props.rows.iter().map(|(name, ty, desc)| html! {<tr><th scope="row"><code>{name}</code></th><td><code>{ty}</code></td><td>{desc}</td></tr>})}</tbody></table></div></section> }
}

#[function_component(ButtonDocs)]
pub fn button_docs() -> Html {
    let count = use_state(|| 0u32);
    let onclick = {
        let count = count.clone();
        Callback::from(move |_| count.set(*count + 1))
    };
    html! {
        <Page title="Button" description="Native button behavior, typed color and size, and an explicit loading state.">
            <Example title="Actions that respond" description="Click the primary action. Loading and disabled states prevent interaction. Buttons default to type=button." code={r#"let count = use_state(|| 0);
let onclick = {
    let count = count.clone();
    Callback::from(move |_| count.set(*count + 1))
};
html! {
    <Button color={ButtonBrandColors::Primary} {onclick}>
        {format!("Clicked {} times", *count)}
    </Button>
}"#}>
                <Button color={ButtonBrandColors::Primary} {onclick}>{format!("Clicked {} times", *count)}</Button>
                <Button text="Saving" loading=true color={ButtonBrandColors::Primary} />
                <Button text="Disabled" disabled=true />
                <p role="status" class="preview-note">{format!("Action count: {}", *count)}</p>
            </Example>
            <Example title="Color, treatment, and scale" description="Combine a color with an independent treatment. Custom classes extend the component." code={r#"<Button text="Outline" color={ButtonBrandColors::Primary}
    style={ButtonStyle::Outline} />
<Button text="Soft" color={ButtonBrandColors::Success}
    style={ButtonStyle::Soft} />
<Button text="Small" size={ButtonSize::Small} />
<Button text="Large" size={ButtonSize::Large} />"#}>
                <Button text="Outline" color={ButtonBrandColors::Primary} style={ButtonStyle::Outline} />
                <Button text="Soft" color={ButtonBrandColors::Success} style={ButtonStyle::Soft} />
                <Button text="Small" size={ButtonSize::Small} />
                <Button text="Large" size={ButtonSize::Large} />
            </Example>
            <Api rows={vec![
                ("text / children", "AttrValue / Html", "Empty by default. Children replace text and support icons or dynamic labels."),
                ("color", "Option<ButtonBrandColors> = None", "Neutral, Primary, Secondary, Accent, Info, Success, Warning, Error, Ghost, Link."),
                ("style", "Option<ButtonStyle> = None", "Outline, Dash, Soft, Ghost, Link."),
                ("size", "Option<ButtonSize> = None", "ExtraSmall, Small, Medium, Large, ExtraLarge. CSS defaults to medium."),
                ("button_type", "ButtonType::Button", "Button, Submit, or Reset. Does not accidentally submit forms."),
                ("disabled / loading / block", "bool = false", "Loading adds an aria-hidden spinner, aria-busy, and disables the button. Block fills the width."),
                ("onclick", "Callback<MouseEvent>", "Native click callback; empty by default."),
                ("id / name / value / aria_label", "Option<AttrValue> = None", "Forwarded native attributes and accessible name."),
                ("class / node_ref", "Classes / NodeRef", "Additional classes and reference to the native button."),
                ("outline / outlinecolor / is_outline", "Option / Option / bool", "Legacy outline props remain available. Prefer style and color; avoid conflicting combinations."),
            ]} />
        </Page>
    }
}

#[function_component(BadgeDocs)]
pub fn badge_docs() -> Html {
    html! {
        <Page title="Badge" description="Small inline labels for status and categories. Pair color with meaningful text.">
            <Example title="Readable status" description="A badge is an inline span, so it works inside headings, cards, or sentences." code={r#"<Badge color={Color::Success} style={BadgeStyle::Soft}>{"Published"}</Badge>
<Badge color={Color::Warning} style={BadgeStyle::Outline}>{"In review"}</Badge>
<Badge color={Color::Error}>{"Needs attention"}</Badge>"#}>
                <Badge color={Color::Success} style={BadgeStyle::Soft}>{"Published"}</Badge>
                <Badge color={Color::Warning} style={BadgeStyle::Outline}>{"In review"}</Badge>
                <Badge color={Color::Error}>{"Needs attention"}</Badge>
            </Example>
            <Example title="Sizes and treatments" description="Five sizes and four optional treatments share the same API." code={r#"<Badge size={Size::ExtraSmall}>{"XS"}</Badge>
<Badge size={Size::Small} style={BadgeStyle::Dash}>{"Small"}</Badge>
<Badge size={Size::Large} color={Color::Primary}>{"Large"}</Badge>
<Badge size={Size::ExtraLarge} style={BadgeStyle::Ghost}>{"Extra large"}</Badge>"#}>
                <Badge size={Size::ExtraSmall}>{"XS"}</Badge><Badge size={Size::Small} style={BadgeStyle::Dash}>{"Small"}</Badge><Badge size={Size::Large} color={Color::Primary}>{"Large"}</Badge><Badge size={Size::ExtraLarge} style={BadgeStyle::Ghost}>{"Extra large"}</Badge>
            </Example>
            <Api rows={vec![
                ("children", "Html (required)", "Text or inline content."),
                ("color", "Option<Color> = None", "Neutral, Primary, Secondary, Accent, Info, Success, Warning, Error."),
                ("size", "Option<Size> = None", "ExtraSmall, Small, Medium, Large, ExtraLarge."),
                ("style", "Option<BadgeStyle> = None", "Outline, Dash, Soft, Ghost."),
                ("class / aria_label", "Classes / Option<AttrValue>", "Additional classes and optional accessible label."),
            ]} />
        </Page>
    }
}

#[function_component(AlertDocs)]
pub fn alert_docs() -> Html {
    let visible = use_state(|| true);
    let onclose = {
        let visible = visible.clone();
        Callback::from(move |_| visible.set(false))
    };
    let restore = {
        let visible = visible.clone();
        Callback::from(move |_| visible.set(true))
    };
    html! {
        <Page title="Alert" description="Contextual messages with live-region semantics and parent-controlled dismissal.">
            <Example title="Dismiss a notification" description="The parent owns visibility. Dismiss the message, then restore it to try again." code={r#"let visible = use_state(|| true);
let onclose = {
    let visible = visible.clone();
    Callback::from(move |_| visible.set(false))
};
html! {
    if *visible {
        <Alert color={AlertColor::Success} dismissible=true {onclose}>
            <span>{"Your changes have been saved."}</span>
        </Alert>
    }
}"#}>
                <div class="w-full">{if *visible { html!{<Alert color={AlertColor::Success} dismissible=true {onclose}><span>{"Your changes have been saved."}</span></Alert>} } else { html!{<p role="status">{"Notification dismissed."}</p>} }}</div>
                <Button text="Restore notification" onclick={restore} style={ButtonStyle::Outline} />
            </Example>
            <Example title="Message severity" description="Routine messages use role=status. Set urgent for an error that should interrupt assistive technology." code={r#"<Alert color={AlertColor::Info} style={AlertStyle::Soft}>
    <span>{"Your next build will use the new settings."}</span>
</Alert>
<Alert color={AlertColor::Warning} style={AlertStyle::Outline}>
    <span>{"Your session expires in five minutes."}</span>
</Alert>
<Alert color={AlertColor::Error} urgent=true>
    <span>{"Unable to save. Check your connection and retry."}</span>
</Alert>"#}>
                <Alert color={AlertColor::Info} style={AlertStyle::Soft}><span>{"Your next build will use the new settings."}</span></Alert>
                <Alert color={AlertColor::Warning} style={AlertStyle::Outline}><span>{"Your session expires in five minutes."}</span></Alert>
                <Alert color={AlertColor::Error} urgent=true><span>{"Unable to save. Check your connection and retry."}</span></Alert>
            </Example>
            <Api rows={vec![
                ("children", "Html (required)", "Message, optional icon, and optional actions."),
                ("color", "Option<AlertColor> = None", "Info, Success, Warning, Error."),
                ("style", "Option<AlertStyle> = None", "Outline, Dash, Soft."),
                ("urgent", "bool = false", "Uses role=alert when true; otherwise role=status."),
                ("dismissible / onclose", "bool = false / Callback<MouseEvent>", "Renders a close button. The parent hides the alert when the callback fires."),
                ("close_label", "AttrValue = Dismiss notification", "Accessible name for the close button."),
                ("class", "Classes", "Additional classes."),
            ]} />
        </Page>
    }
}

#[function_component(CardDocs)]
pub fn card_docs() -> Html {
    let saved = use_state(|| false);
    let onclick = {
        let saved = saved.clone();
        Callback::from(move |_| saved.set(!*saved))
    };
    html! {
        <Page title="Card" description="Compose a container, body, heading, and actions. Bring your own content and state.">
            <Example title="A composed card" description="CardTitle renders an h3. CardActions accepts layout classes, and every part accepts children." code={r#"let saved = use_state(|| false);
let onclick = {
    let saved = saved.clone();
    Callback::from(move |_| saved.set(!*saved))
};
// Inside html!:
<Card style={CardStyle::Border} size={Size::Medium} class="max-w-sm bg-base-100">
    <CardBody>
        <Badge color={Color::Success} style={BadgeStyle::Soft}>{"New"}</Badge>
        <CardTitle>{"Your next project"}</CardTitle>
        <p>{"Build it in Rust. Give it a little character."}</p>
        <CardActions class="justify-end">
            <Button color={ButtonBrandColors::Primary} {onclick}>
                {if *saved { "Saved" } else { "Save project" }}
            </Button>
        </CardActions>
    </CardBody>
</Card>"#}>
                <Card style={CardStyle::Border} size={Size::Medium} class="max-w-sm bg-base-100"><CardBody><Badge color={Color::Success} style={BadgeStyle::Soft}>{"New"}</Badge><CardTitle>{"Your next project"}</CardTitle><p>{"Build it in Rust. Give it a little character."}</p><CardActions class="justify-end"><Button color={ButtonBrandColors::Primary} {onclick}>{if *saved { "Saved" } else { "Save project" }}</Button></CardActions><p role="status">{if *saved { "Project saved to your collection." } else { "Ready when you are." }}</p></CardBody></Card>
            </Example>
            <Example title="Compact treatment" description="Use sizes for internal spacing, and classes for width, background, or responsive layouts." code={r#"<Card style={CardStyle::Dash} size={Size::Small} class="max-w-sm bg-base-100">
    <CardBody>
        <CardTitle>{"Keep it compact"}</CardTitle>
        <p>{"A smaller card for supporting information."}</p>
    </CardBody>
</Card>"#}>
                <Card style={CardStyle::Dash} size={Size::Small} class="max-w-sm bg-base-100"><CardBody><CardTitle>{"Keep it compact"}</CardTitle><p>{"A smaller card for supporting information."}</p></CardBody></Card>
            </Example>
            <Api rows={vec![
                ("Card: children / class", "Html / Classes", "Children required; class defaults empty."),
                ("Card: size / style", "Option<Size> / Option<CardStyle>", "Five sizes; Border or Dash treatment. Both default to None."),
                ("Card: side / image_full", "bool = false", "Side-by-side image layout or full-image background; supply a figure child for images."),
                ("Card: aria_label", "Option<AttrValue> = None", "Optional accessible label."),
                ("CardBody: children / class", "Html / Classes", "Required children, optional classes."),
                ("CardTitle: children / class", "Html / Classes", "Required heading content; renders h3. Optional classes."),
                ("CardActions: children / class", "Html / Classes", "Required actions, optional classes (for example justify-end)."),
            ]} />
        </Page>
    }
}

#[function_component(InputDocs)]
pub fn input_docs() -> Html {
    let name = use_state(String::new);
    let oninput = {
        let name = name.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                name.set(input.value());
            }
        })
    };
    html! {
        <Page title="Text input" description="Native form inputs with controlled values, validation attributes, and label support.">
            <Example title="Controlled input" description="Type a name to update the preview. Link visible labels and help text with id and describedby." code={r#"use web_sys::HtmlInputElement;
let name = use_state(String::new);
let oninput = {
    let name = name.clone();
    Callback::from(move |event: InputEvent| {
        if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
            name.set(input.value());
        }
    })
};
html! {
    <>
    <label for="display-name">{"Display name"}</label>
    <TextInput id="display-name" name="display_name"
        value={(*name).clone()} {oninput}
        placeholder="Ada Lovelace" describedby="name-help" />
    <p id="name-help">{"Shown on your public profile."}</p>
    </>
}"#}>
                <div class="input-demo"><label for="display-name">{"Display name"}</label><TextInput id="display-name" name="display_name" value={(*name).clone()} {oninput} placeholder="Ada Lovelace" describedby="name-help" autocomplete="nickname" /><p id="name-help">{"Shown on your public profile."}</p><p role="status">{if name.is_empty() { "Your preview will appear here.".to_string() } else { format!("Hello, {}!", *name) }}</p></div>
            </Example>
            <Example title="Validation and native states" description="Use native validation for form submission. An invalid state also needs an explanatory message." code={r#"<label for="email">{"Email address"}</label>
<TextInput id="email" input_type={TextInputTypes::Email}
    name="email" required=true invalid=true
    color={Color::Error} describedby="email-error" />
<p id="email-error">{"Enter a valid email address."}</p>
<TextInput aria_label="Disabled input" disabled=true placeholder="Disabled" />
<TextInput aria_label="Read-only input" readonly=true value="Read only" />"#}>
                <div class="input-demo"><label for="email">{"Email address"}</label><TextInput id="email" input_type={TextInputTypes::Email} name="email" required=true invalid=true color={Color::Error} describedby="email-error" /><p id="email-error" class="text-error">{"Enter a valid email address."}</p></div>
                <TextInput aria_label="Disabled input" disabled=true placeholder="Disabled" /><TextInput aria_label="Read-only input" readonly=true value="Read only" />
            </Example>
            <Api rows={vec![
                ("input_type", "TextInputTypes::Text", "Text, Number, Email, Password."),
                ("value", "Option<AttrValue> = None", "Controlled when provided; omit for an uncontrolled input."),
                ("id / name", "Option<AttrValue> / AttrValue", "Label association and native form field name. Defaults None / empty."),
                ("placeholder / autocomplete", "Option<AttrValue> = None", "Native hints; placeholder does not replace a visible label."),
                ("color / size", "Option<Color> / Option<Size>", "Shared semantic colors and five sizes. Defaults None."),
                ("disabled / readonly / required", "bool = false", "Native input states and validation."),
                ("invalid / describedby / aria_label", "bool / Option<AttrValue>", "aria-invalid (false by default), help or error text ID, optional accessible name."),
                ("minlength / maxlength", "Option<usize> = None", "Text length constraints."),
                ("min / max / step / pattern", "Option<AttrValue> = None", "Native numeric constraints and text validation pattern."),
                ("oninput / onchange / onblur", "Callback<InputEvent / Event / FocusEvent>", "Forwarded native events; empty by default."),
                ("class / node_ref", "Classes / NodeRef", "Additional classes and reference to the native input."),
            ]} />
        </Page>
    }
}

#[function_component(Overview)]
pub fn overview() -> Html {
    html! {
        <article>
            <header class="overview-heading"><span class="version">{"Yew 0.23 / DaisyUI 5"}</span><h1>{"A little less CSS.
    A lot more Rust."}</h1><p>{"DaisyUI components, expressed as typed Yew building blocks. Explore the live examples, then take the code into your own project."}</p><a class="btn btn-primary" href="#/daisyui/button">{"Explore components"}</a><a class="btn btn-ghost" href="#/getting-started">{"Installation guide"}</a></header>
            <div class="overview-sample"><div><span class="sample-caption">{"From props to pixels"}</span><h2>{"The API is the example."}</h2><p>{"Choose a color. Add your content. Keep native browser behavior."}</p></div><div class="sample-components"><Badge color={Color::Success} style={BadgeStyle::Soft}>{"Ready to compose"}</Badge><Button text="Build something" color={ButtonBrandColors::Primary} /><TextInput aria_label="Example project name" placeholder="Your next project" /></div><pre><code>{r#"use daisyui::prelude::*;

html! {
    <Button color={ButtonBrandColors::Primary}>
        {"Build something"}
    </Button>
}"#}</code></pre></div>
            <section class="component-index"><h2>{"Five components, ready to use"}</h2><p>{"Each includes typed variants, live examples, native behavior, and a props reference."}</p><div class="component-links">{for [("button", "Button", "Actions, sizes, loading, and callbacks"), ("badge", "Badge", "Inline status and semantic colors"), ("alert", "Alert", "Live messages and controlled dismissal"), ("card", "Card", "Composable content and actions"), ("text_input", "Text input", "Controlled values and native validation")].into_iter().map(|(slug, title, desc)| html! {<a href={format!("#/daisyui/{slug}")}><h3>{title}<span aria-hidden="true">{"↗"}</span></h3><p>{desc}</p></a>})}</div></section>
            <section class="support-note"><h2>{"An honest starting point"}</h2><p>{"These five components are the supported foundation. The repository also contains earlier wrappers and Heroicons; those remain experimental and may need DaisyUI 5 migration work."}</p></section>
        </article>
    }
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
