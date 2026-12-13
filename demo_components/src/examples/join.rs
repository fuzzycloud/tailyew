use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Join>
        <a href="#/components" class="btn join-item">{"Components"}</a>
        <a href="#/getting-started" class="btn join-item">{"Guide"}</a>
        <a href="colophon/" class="btn join-item">{"Colophon"}</a>
        </Join>
    }
}
