use crate::HeroIconsRoute;
use demo_components::hero_icons::{outlined, solid};
use yew::prelude::*;
use yew_router::prelude::*;

fn switch(route: &HeroIconsRoute) -> Html {
    match route {
        HeroIconsRoute::OutLined => html! {<outlined::Demos />},
        HeroIconsRoute::Solid => html! {<solid::Demo />},
    }
}

#[function_component(Route)]
pub fn route() -> Html {
    html! {
        <div>
            <header class="page-heading"><h1>{"Heroicons"}</h1><p>{"Experimental SVG wrappers. Choose an icon family to explore."}</p><a class="btn btn-sm btn-ghost" href="#/heroicons/outlined">{"Outlined"}</a><a class="btn btn-sm btn-ghost" href="#/heroicons/solid">{"Solid"}</a></header>
            <div>
                 <Switch<HeroIconsRoute> render={|route: HeroIconsRoute| switch(&route)} />
            </div>
        </div>
    }
}
