use crate::DaisyRoute;
use demo_components::daisyui::{
    alert, avatar, badge, button, card, carousel, collapse, divider, drawer, dropdown, home,
    indicator, link, menu, modal, nav, radio, select, step, tab, table, text_input, textarea,
    toggle, tooltip,
};
use yew::prelude::*;
use yew_router::prelude::*;

fn switch(route: &DaisyRoute) -> Html {
    match route {
        DaisyRoute::NotFound => {
            html! { <section class="page-heading"><h1>{"Component not found"}</h1><a href="#/">{"Browse supported components"}</a></section> }
        }
        DaisyRoute::Button => html! {<button::Demo />},
        DaisyRoute::Drawer => html! {<drawer::Demo />},
        DaisyRoute::Card => html! {<card::Demo />},
        DaisyRoute::Avatar => html! {<avatar::Demo />},
        DaisyRoute::Carousel => html! {<carousel::Demo />},
        DaisyRoute::Collapse => html! {<collapse::Demo />},
        DaisyRoute::Table => html! {<table::Demo />},
        DaisyRoute::Tooltip => html! {<tooltip::Demo />},
        DaisyRoute::TextInput => html! {<text_input::Demo />},
        DaisyRoute::Select => html! {<select::Demo />},
        DaisyRoute::Toggle => html! {<toggle::Demo />},
        DaisyRoute::Indicator => html! {<indicator::Demo />},
        DaisyRoute::Menu => html! {<menu::Demo />},
        DaisyRoute::Step => html! {<step::Demo />},
        DaisyRoute::Tab => html! {<tab::Demo />},
        DaisyRoute::Link => html! {<link::Demo />},
        DaisyRoute::Nav => html! {<nav::Demo />},
        DaisyRoute::Home => html! {<home::Demo />},
        DaisyRoute::Modal => html! {<modal::Demo />},
        DaisyRoute::Dropdown => html! {<dropdown::Demo />},
        DaisyRoute::Badge => html! {<badge::Demo />},
        DaisyRoute::Textarea => html! {<textarea::Demo />},
        DaisyRoute::Radio => html! {<radio::Demo />},
        DaisyRoute::Divider => html! {<divider::Demo />},
        DaisyRoute::Alert => html! {<alert::Demo />},
    }
}

#[function_component(Route)]
pub fn route() -> Html {
    html! { <Switch<DaisyRoute> render={|route: DaisyRoute| switch(&route)} /> }
}
