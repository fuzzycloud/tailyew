use yew::prelude::*;
use yew_router::prelude::*;

mod hero_icons_demo;
mod home;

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
    #[at("/daisyui/:component")]
    DaisyUI { component: String },
    #[at("/components")]
    Components,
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
        Route::DaisyUIRoot | Route::Components => {
            html! { <demo_components::catalog::CatalogIndex /> }
        }
        Route::DaisyUI { component } => {
            html! { <demo_components::catalog::ComponentPage slug={component.clone()} /> }
        }
        Route::HeroIconsRoot => html! { <demo_components::hero_icons::outlined::Demos /> },
        Route::HeroIcons => html! {
            <hero_icons_demo::route::Route />
        },
    }
}

#[function_component(Navigation)]
fn navigation() -> Html {
    let location = use_location().expect("navigation must be inside HashRouter");
    html! { <demo_components::catalog::CatalogNavigation path={location.path().to_owned()} /> }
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
    use_effect_with(*dark, |dark| {
        if let Some(root) = browser_document().document_element() {
            let _ = root.set_attribute("data-theme", if *dark { "dark" } else { "light" });
        }
        || ()
    });
    html! {
        <HashRouter>
          <div class="docs-app">
            <a class="skip-link" href="#main-content" onclick={skip}>{"Skip to content"}</a>
            <header class="site-header"><a href="#/" class="brand"><span class="brand-mark" aria-hidden="true">{"ty"}</span>{"TailYew"}</a><span class="header-caption">{"DaisyUI, in Rust."}</span><a href="https://github.com/fuzzycloud/tailyew" class="repository-link">{"GitHub"}</a><button class="btn btn-sm btn-ghost" type="button" onclick={toggle} aria-pressed={(*dark).to_string()}>{if *dark { "Light theme" } else { "Dark theme" }}</button></header>
            <div class="docs-layout"><aside class="sidebar"><Navigation /><div class="sidebar-note"><strong>{"Small pieces. Real interfaces."}</strong><p>{"Built with the same components you’re exploring."}</p></div></aside>
              <main ref={main_ref} id="main-content" tabindex="-1"><Switch<Route> render={|route: Route| switch(&route)} /></main>
            </div><footer class="site-footer">{"TailYew"}<span>{"Typed components for Yew. Styled with DaisyUI."}</span><a href="colophon/">{"About / Colophon"}</a><a href="https://github.com/fuzzycloud/tailyew">{"Source code"}</a></footer>
          </div>
        </HashRouter>
    }
}

fn main() {
    let root = browser_document()
        .get_element_by_id("app")
        .expect("app mount element");
    yew::Renderer::<App>::with_root(root).render();
}

fn browser_document() -> web_sys::Document {
    web_sys::window()
        .and_then(|window| window.document())
        .expect("browser document")
}
