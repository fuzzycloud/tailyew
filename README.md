# TailYew

Typed [DaisyUI](https://daisyui.com/) components for [Yew](https://yew.rs/), written in Rust.

The workspace uses **Yew 0.23**, **DaisyUI 5**, and **Tailwind CSS 4**. The documentation is itself a Yew app, with interactive examples, copyable source, light/dark themes, and prop references.

## Component status

| Component | Supported features |
| --- | --- |
| `Button` | Semantic colors, five sizes, outline/dash/soft/ghost/link styles, children or dynamic text, click callbacks, loading/disabled/block states, native form attributes and node reference |
| `Badge` | Eight semantic colors, five sizes, outline/dash/soft/ghost treatments, inline content and accessible label |
| `Alert` | Four severities, outline/dash/soft treatments, status/alert semantics, parent-controlled dismissal and accessible close button |
| `Card` | Five sizes, border/dash treatments, side/image layouts, composable body, heading and actions |
| `TextInput` | Text/email/password/number types, controlled or uncontrolled values, colors/sizes, native events, disabled/read-only/required states, validation constraints, label/help associations and node reference |

**Other wrappers and Heroicons remain experimental.** They compile with the current workspace but have not received a complete DaisyUI 5 API or accessibility review. This update does not claim complete DaisyUI coverage. The crates are not published to crates.io yet.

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
- `#/daisyui/button`, `#/daisyui/badge`, `#/daisyui/alert`, `#/daisyui/card`, `#/daisyui/text_input` — live examples and full props tables
- `#/heroicons/outlined`, `#/heroicons/solid` — experimental icon gallery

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

- `Color`: `Neutral`, `Primary`, `Secondary`, `Accent`, `Info`, `Success`, `Warning`, `Error` (Badge/TextInput).
- `Size`: `ExtraSmall`, `Small`, `Medium`, `Large`, `ExtraLarge` (Badge/TextInput/Card).
- Button retains `ButtonBrandColors` and `ButtonSize` for compatibility. It also has `ButtonStyle`; new code should prefer `style` plus `color` over legacy outline props. `ButtonTag` is a legacy enum, not a rendered tag selector.
- Defaults leave visual variants to DaisyUI. `class` appends classes; avoid specifying conflicting variants in both typed props and custom classes.
- Buttons default to `type="button"`. Use `button_type={ButtonType::Submit}` inside a form when submission is intended. `loading` sets `aria-busy`, adds a hidden-from-AT spinner and disables the native button.
- `Button` children replace its `text` fallback. `text`, input values, and attributes accept dynamic `AttrValue` strings.
- Alert visibility belongs to the parent: `dismissible=true` exposes the close button and `onclose` callback. Routine messages use `role="status"`; `urgent=true` switches to `role="alert"`.
- Give every input a visible `<label for="...">` and matching `id`. Connect help/error text with `describedby`. `invalid` sets `aria-invalid`; it does not perform validation itself. Native `required`, `pattern`, length, and numeric constraints apply during native form validation.
- Provide `value` and update it in `oninput` for controlled inputs; omit `value` for uncontrolled inputs. `node_ref` exposes the native element when needed.
- CardTitle renders an `h3`; choose the surrounding page headings accordingly. Images belong in a `<figure>` child; provide meaningful `alt` text. `side` and `image_full` select layouts.

For typed input event targets, add `web-sys = { version = "0.3", features = ["HtmlInputElement"] }` to your Rust dependencies and use `event.target_dyn_into::<web_sys::HtmlInputElement>()` in an `oninput` handler. The input docs include a complete controlled-value example.

Use the docs site's props tables for every prop, type, and default. Generate Rust API documentation with `cargo doc -p daisyui --no-deps`.

## Build, test, and publish

```sh
cargo fmt --all --check
cargo test --workspace
cargo check --workspace --target wasm32-unknown-unknown
npm run build:demo
```

The rendering tests verify form-safe defaults, loading/accessibility state, badge semantics, alert roles, card composition, and input attribute forwarding. Browser smoke checks cover navigation and interactive examples.

`npm run build:demo` generates the minified stylesheet and a release WebAssembly site in **`docs/`**. Preview that build with [miniserve](https://github.com/svenstaro/miniserve), a Rust static file server:

```sh
cargo install miniserve --locked
npm run preview:demo
```

Open **http://localhost:8000**. The preview serves the existing build; use `npm run dev:demo` for development with automatic rebuilds.

Rust release optimization and LTO are enabled; the optional Binaryen pass is disabled to avoid a separate optimizer download.

The [GitHub Actions workflow](.github/workflows/ci.yml) checks formatting, runs tests and Clippy, validates the WebAssembly target, and builds the production docs on pull requests and pushes to `main`. It also supports manual runs from the Actions tab. Pull requests upload a build artifact for inspection. Successful runs on `main` deploy that same tested artifact to [GitHub Pages](https://fuzzycloud.github.io/tailyew/).

In **Settings → Pages → Build and deployment**, select **GitHub Actions** as the source. The workflow uses the `github-pages` environment and GitHub's built-in token; no deployment secret is required. Relative asset paths and hash routing support the `/tailyew/` project path. Generated `docs/` files remain available for local previews, while deployment rebuilds the site from source.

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
| `demo_components/` | Interactive documentation and legacy examples |
| `demo/` | Router, responsive docs shell, Tailwind source, Trunk configuration |
| `docs/` | Generated production site; regenerate rather than edit |
