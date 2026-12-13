use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Hover3d class="max-w-xs">
        <figure class="rounded-box overflow-hidden">
        <img src="assets/forest.svg" width="320" height="200" alt="A green forest illustration" />
        </figure>
        </Hover3d>
    }
}
