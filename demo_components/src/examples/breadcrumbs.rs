use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Breadcrumbs aria_label="Breadcrumb">
        <ul>
        <li>
        <a href="#/">{"Home"}</a>
        </li>
        <li>
        <a href="#/components">{"Components"}</a>
        </li>
        <li aria-current="page">{"Breadcrumbs"}</li>
        </ul>
        </Breadcrumbs>
    }
}
