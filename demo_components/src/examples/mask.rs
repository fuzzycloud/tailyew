use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <>
        <Mask variants={vec![MaskVariant::Squircle]} class="w-32 h-32">
        <img src="assets/forest.svg" class="w-full h-full object-cover" alt="Forest in a squircle" />
        </Mask>
        <Mask variants={vec![MaskVariant::Heart]} class="w-32 h-32">
        <img src="assets/sunset.svg" class="w-full h-full object-cover" alt="Sunset in a heart" />
        </Mask>
        </>
    }
}
