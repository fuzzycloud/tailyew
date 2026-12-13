use yew::prelude::*;
use yew_router::prelude::*;

mod daisyui_demo;
mod hero_icons_demo;
mod home;

#[derive(Clone, Routable, PartialEq)]
pub enum DaisyRoute {
    #[not_found]
    #[at("/daisyui/404")]
    NotFound,
    #[at("/daisyui/button")]
    Button,
    #[at("/daisyui/drawer")]
    Drawer,
    #[at("/daisyui/card")]
    Card,
    #[at("/daisyui/avatar")]
    Avatar,
    #[at("/daisyui/carousel")]
    Carousel,
    #[at("/daisyui/collapse")]
    Collapse,
    #[at("/daisyui/table")]
    Table,
    #[at("/daisyui/tooltip")]
    Tooltip,
    #[at("/daisyui/text_input")]
    TextInput,
    #[at("/daisyui/select")]
    Select,
    #[at("/daisyui/toggle")]
    Toggle,
    #[at("/daisyui/indicator")]
    Indicator,
    #[at("/daisyui/menu")]
    Menu,
    #[at("/daisyui/step")]
    Step,
    #[at("/daisyui/tab")]
    Tab,
    #[at("/daisyui/link")]
    Link,
    // #[at("/daisyui/alert")]
    // Alert,
    #[at("/daisyui/nav")]
    Nav,
    #[at("/daisyui/home")]
    Home,
    #[at("/daisyui/modal")]
    Modal,
    #[at("/daisyui/dropdown")]
    Dropdown,
    #[at("/daisyui/badge")]
    Badge,
    #[at("/daisyui/textarea")]
    Textarea,
    #[at("/daisyui/radio")]
    Radio,
    #[at("/daisyui/divider")]
    Divider,
    #[at("/daisyui/alert")]
    Alert,
}
#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/getting-started")]
    GettingStarted,
    #[not_found]
    #[at("/404")]
    NotFound,
    #[at("/daisyui")]
    DaisyUIRoot,
    #[at("/daisyui/*")]
    DaisyUI,
    #[at("/heroicons")]
    HeroIconsRoot,
    #[at("/heroicons/*")]
    HeroIcons,
}

#[derive(Clone, Routable, PartialEq)]
pub enum HeroIconsRoute {
    #[at("/heroicons/outlined")]
    OutLined,
    #[at("/heroicons/solid")]
    Solid,
}

fn switch(route: &Route) -> Html {
    match route {
        Route::GettingStarted => html! { <demo_components::docs::GettingStarted /> },
        Route::NotFound => {
            html! { <section class="page-heading"><h1>{"Page not found"}</h1><a href="#/">{"Back to overview"}</a></section> }
        }
        Route::Home => html! {
            <home::Route />
        },
        Route::DaisyUIRoot => html! { <demo_components::docs::Overview /> },
        Route::DaisyUI => html! {
            <daisyui_demo::route::Route />
        },
        Route::HeroIconsRoot => html! { <demo_components::hero_icons::outlined::Demos /> },
        Route::HeroIcons => html! {
            <hero_icons_demo::route::Route />
        },
    }
}

#[function_component(Navigation)]
fn navigation() -> Html {
    let location = use_location().expect("navigation must be inside HashRouter");
    let current = location.path();
    html! {
        <nav aria-label="Documentation">
            <a href="#/" aria-current={(current == "/").then_some("page")}>{"Overview"}</a>
            <a href="#/getting-started" aria-current={(current == "/getting-started").then_some("page")}>{"Getting started"}</a>
            <h2>{"Components"}</h2>
            {for [("button","Button"),("badge","Badge"),("alert","Alert"),("card","Card"),("text_input","Text input")].into_iter().map(|(slug,title)| {
                let path = format!("/daisyui/{slug}");
                html! { <a href={format!("#{path}")} aria-current={(current == path).then_some("page")}>{title}<span class="nav-dot" aria-hidden="true" /></a> }
            })}
            <h2>{"More"}</h2>
            <a href="#/heroicons/outlined" aria-current={current.starts_with("/heroicons").then_some("page")}>{"Heroicons"}<span class="experimental">{"Experimental"}</span></a>
        </nav>
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let main_ref = use_node_ref();
    let skip = {
        let main_ref = main_ref.clone();
        Callback::from(move |event: MouseEvent| {
            event.prevent_default();
            if let Some(main) = main_ref.cast::<web_sys::HtmlElement>() {
                let _ = main.focus();
            }
        })
    };
    let dark = use_state(|| false);
    let toggle = {
        let dark = dark.clone();
        Callback::from(move |_| dark.set(!*dark))
    };
    html! {
        <HashRouter>
          <div class="docs-app" data-theme={if *dark { "dark" } else { "light" }}>
            <a class="skip-link" href="#main-content" onclick={skip}>{"Skip to content"}</a>
            <header class="site-header"><a href="#/" class="brand"><span class="brand-mark" aria-hidden="true">{"ty"}</span>{"TailYew"}</a><span class="header-caption">{"DaisyUI, in Rust."}</span><a href="https://github.com/fuzzycloud/tailyew" class="repository-link">{"GitHub"}</a><button class="btn btn-sm btn-ghost" type="button" onclick={toggle} aria-pressed={(*dark).to_string()}>{if *dark { "Light theme" } else { "Dark theme" }}</button></header>
            <div class="docs-layout"><aside class="sidebar"><Navigation /><div class="sidebar-note"><strong>{"Small pieces. Real interfaces."}</strong><p>{"Built with the same components you’re exploring."}</p></div></aside>
              <main ref={main_ref} id="main-content" tabindex="-1"><Switch<Route> render={|route: Route| switch(&route)} /></main>
            </div><footer class="site-footer">{"TailYew"}<span>{"Typed components for Yew. Styled with DaisyUI."}</span><a href="https://github.com/fuzzycloud/tailyew">{"Source code"}</a></footer>
          </div>
        </HashRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
