use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Diff label="Compare the forest and ocean illustrations" class="aspect-video w-full max-w-lg" before={html!{<img src="assets/forest.svg" width="320" height="200" alt="Before: green forest" />}} after={html!{<img src="assets/ocean.svg" width="320" height="200" alt="After: blue ocean" />}} />
    }
}
