use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <HoverGallery class="max-w-xs rounded-box">
        <img src="assets/forest.svg" width="320" height="200" alt="Green forest view" />
        <img src="assets/ocean.svg" width="320" height="200" alt="Blue ocean view" />
        <img src="assets/sunset.svg" width="320" height="200" alt="Orange sunset view" />
        </HoverGallery>
    }
}
