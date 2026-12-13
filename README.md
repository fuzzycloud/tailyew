# TailYew

Typed [DaisyUI](https://daisyui.com/) components for [Yew](https://yew.rs/), written in Rust.

The workspace uses **Yew 0.23**, **DaisyUI 5**, and **Tailwind CSS 4**. The documentation is itself a Yew app, with interactive examples, copyable source, light/dark themes, and prop references.

## Component coverage

TailYew covers all **68 component families in the DaisyUI 5.8.3 reference**. Each has a typed wrapper, a compiled live example, behavior notes, and a props table in the searchable catalog.

| Category | Components |
| --- | --- |
| Actions | Button, Dropdown, FAB, Modal, Swap, Theme controller |
| Forms | Calendar, Checkbox, Fieldset, File input, Filter, Text input, Label, OTP, Radio, Range, Rating, Select, Textarea, Toggle, Validator |
| Navigation | Breadcrumbs, Dock, Link, Megamenu, Menu, Navbar, Pagination, Steps, Tabs |
| Feedback | Alert, Countdown, Loading, Progress, Radial progress, Skeleton, Status, Toast, Tooltip |
| Data display | Accordion, Avatar, Badge, Card, Carousel, Chat, Collapse, Diff, Hover gallery, Kbd, List, Stat, Table, Text rotate, Timeline |
| Layout | Aura, Divider, Drawer, Footer, Hero, Hover 3D, Indicator, Join, Mask, Stack |
| Mockups | Browser, Code, Phone, Window |

Native controls expose browser attributes and events. Managed components provide behavior such as dialog focus handling, drawer state, tab keyboard navigation, and controlled pagination. Composable styling wrappers expose element-specific `variants` enums and leave application behavior to their children. Coverage means a wrapper and a working example for every family, rather than every possible application interaction or CSS combination. Heroicons remain experimental. The crates are not published to crates.io yet.

## Run the documentation

Prerequisites: stable Rust (Yew requires Rust 1.84 or newer), Node.js 20+ with npm, and Trunk. Install the browser target and Trunk once:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
npm ci
npm run dev:demo
```

Open **http://localhost:8000**. The development command generates CSS first, then starts the CSS watcher and Trunk together. Both stop when the command exits.

Documentation routes:

- `#/` — overview
- `#/getting-started` — setup guide
- `#/components` — searchable catalog of all 68 families
- `#/daisyui/<component>` — live example, compiled source, behavior notes, and props
- `colophon/` — the static story and people behind TailYew
- `#/heroicons/outlined`, `#/heroicons/solid` — experimental icon gallery

The previous `text_input`, `nav`, and `step` component URLs resolve to their current catalog entries.

## Use in another Yew application

From a sibling app next to a checkout of this repository:

```toml
[dependencies]
yew = { version = "0.23", features = ["csr"] }
daisyui = { path = "../tailyew/daisyui" }
```

Import the prelude and compose native components:

```rust
use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(ProjectCard)]
fn project_card() -> Html {
    let saved = use_state(|| false);
    let onclick = {
        let saved = saved.clone();
        Callback::from(move |_| saved.set(true))
    };

    html! {
        <Card style={CardStyle::Border} class="max-w-sm bg-base-100">
            <CardBody>
                <Badge color={Color::Success} style={BadgeStyle::Soft}>
                    {"New"}
                </Badge>
                <CardTitle>{"My Rust project"}</CardTitle>
                <p>{"Native behavior, typed props, your content."}</p>
                <CardActions class="justify-end">
                    <Button color={ButtonBrandColors::Primary} {onclick}>
                        {if *saved { "Saved" } else { "Save project" }}
                    </Button>
                </CardActions>
            </CardBody>
        </Card>
    }
}
```

### CSS is required

These crates render markup and classes; your application must generate the stylesheet. Install the CSS tooling:

```sh
npm install -D tailwindcss@^4 @tailwindcss/cli@^4 daisyui@^5
```

For an app next to this checkout, put this in `styles/input.css`. Source paths are relative to the stylesheet. **Scan the wrappers as well as your application**, because the Rust enums contain the literal variant class names.

```css
@import "tailwindcss";
@source "../src";
@source "../../tailyew/daisyui/src";
@plugin "daisyui" {
  themes: light --default, dark;
}
```

Generate and include the stylesheet in the app's Trunk HTML:

```sh
npx @tailwindcss/cli -i styles/input.css -o styles/output.css --watch
```

```html
<link data-trunk rel="rust" />
<link data-trunk rel="css" href="./styles/output.css" />
```

The workspace already scans `demo`, `demo_components`, `daisyui`, and `hero_icons` explicitly. Avoid dynamically constructing class names in your app: Tailwind needs complete literal classes in scanned files.

### Component conventions

- Native controls use shared `Color` and `Size` enums where supported. Composition primitives use their own typed `variants` vectors, for example `TableVariant::Zebra` and `TableVariant::Small`.
- `class` adds literal utility classes. Avoid conflicting variants in props and custom classes. Common composition props forward native IDs, accessible labels, roles, styles, references, and click callbacks.
- Buttons default to `type="button"`. Use `ButtonType::Submit` inside native forms. `loading` disables activation, adds a decorative spinner, and sets `aria-busy`.
- Inputs, textareas, selects, checkboxes, radios, and toggles support controlled values; omit optional `value` or `checked` to retain native uncontrolled behavior. Give every input a visible label and connect help text with `describedby`.
- Use `web-sys = { version = "0.3", features = ["HtmlInputElement", "HtmlSelectElement", "HtmlTextAreaElement"] }` for typed event targets. The compiled examples demonstrate native event handling.
- Modal uses native `<dialog>` and `showModal`, including focus containment, Escape dismissal, and focus restoration. Set `open=false` in `onclose`. Supply an accessible name and handle `onerror` when opening can fail.
- Drawer is a nonmodal sidebar. Its trigger, side, and close button share context; closed content is inert. Give each drawer a unique `id`.
- `TabSet` manages selection, linked panels, arrow keys, Home/End, roving focus, and disabled tabs. Raw `Tabs` and `Tab` are lower-level composition pieces.
- Pagination, Rating, Filter, and value displays leave application state to the caller. Countdown does not start a timer; Toast does not impose automatic dismissal; Carousel uses native scrolling rather than autoplay.
- The calendar is a DaisyUI Cally adapter. It requires the optional JavaScript module described below; its Rust `onvalue` callback emits the selected ISO date.
- Native validation is available through `Validator` or `validator=true` on supported controls. Link `ValidatorHint` through `describedby`. Client validation does not replace server validation.
- Hover 3D, hover galleries, masks, mockups, and other visual wrappers are composition primitives. Their component pages explain structure and accessibility boundaries. Reduced-motion preferences are respected by the demo stylesheet.

The live props tables are checked against the Rust source in CI. After editing a public prop struct, run `npm run docs:sync-api` and `cargo fmt --all`. The source examples shown in the docs are the actual Rust modules compiled into the demo.

Generate complete Rust API documentation with `cargo doc -p daisyui --no-deps`.

### Optional calendar adapter

DaisyUI supplies calendar styles; the Cally web component supplies date selection. This workspace bundles **cally 0.10.1 locally**, without a runtime CDN dependency. For another Trunk application:

```sh
npm install cally@0.10.1
```

```html
<!-- Adjust the relative path to your application's HTML file. -->
<script data-trunk type="module" src="./node_modules/cally/dist/cally.js"></script>
```

Then use `<Calendar onvalue={your_date_callback} />`. The calendar example is compiled with the demo and includes controlled date selection.

## Build, test, and publish

```sh
cargo fmt --all --check
cargo test --workspace
cargo check --workspace --target wasm32-unknown-unknown
npm run docs:check-api
npm run build:demo
```

Integration tests verify native form semantics, disclosures, linked tab panels, dialogs, inert drawer content, bounded numerical values, pagination, and the original component behaviors. Another test server-renders all 68 documentation pages and checks catalog coverage. Browser validation exercises native interactions, calendar selection, responsive layouts, and the JavaScript-free colophon.

`npm run build:demo` generates the minified stylesheet and a release WebAssembly site in **`docs/`**. Preview that build with [miniserve](https://github.com/svenstaro/miniserve), a Rust static file server:

```sh
cargo install miniserve --locked
npm run preview:demo
```

Open **http://localhost:8000**. The preview serves the existing build; use `npm run dev:demo` for development with automatic rebuilds.

Rust release optimization and LTO are enabled; the optional Binaryen pass is disabled to avoid a separate optimizer download.

The [GitHub Actions workflow](.github/workflows/ci.yml) checks formatting and API-reference drift, runs tests and Clippy, validates the WebAssembly target, and builds the production docs on pull requests and pushes to `main`. It also supports manual runs from the Actions tab. Pull requests upload a build artifact for inspection. Successful runs on `main` deploy that same tested artifact to [GitHub Pages](https://fuzzycloud.github.io/tailyew/).

In **Settings → Pages → Build and deployment**, select **GitHub Actions** as the source. The workflow uses the `github-pages` environment and GitHub's built-in token; no deployment secret is required. Relative asset paths and hash routing support the `/tailyew/` project path. Generated `docs/` files remain available for local previews, while deployment rebuilds the site from source.

## Maintainers and colophon

TailYew is built and maintained by [Fuzzy Cloud](https://fuzzycloud.in/) and [Kunjan Dalal](https://kunjan.in/). The [colophon](https://fuzzycloud.github.io/tailyew/colophon/) explains the project, design choices, and tools. It is a real static page with descriptive links, canonical metadata, and structured attribution, available without JavaScript. The documentation footer credits the maintainers without distracting from the component examples.

The original example illustrations are included under `demo/assets/`. Upstream DaisyUI reference descriptions and the locally bundled Cally adapter are credited in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Workspace

The [vibe-architect](https://github.com/kunjee17/vibe-architect) plugin is enabled for this project through `.claude/settings.json`. Claude Code uses that file to register the marketplace and enable its skills. On a fresh checkout, install the project plugin with:

```sh
claude plugin marketplace add kunjee17/vibe-architect --scope project
claude plugin install vibe-architect@vibe-architect --scope project
```

See the upstream prerequisites before using its issue-to-PR workflows; installing the plugin does not scaffold project rules.

| Directory | Purpose |
| --- | --- |
| `daisyui/` | Reusable wrappers, shared visual enums, rendering tests |
| `hero_icons/` | Experimental SVG icon components |
| `demo_components/` | Catalog metadata, compile-tested examples, and documentation tests |
| `demo/` | Responsive docs shell, original illustrations, static colophon, Tailwind and Trunk setup |
| `docs/` | Generated production site; regenerate rather than edit |
