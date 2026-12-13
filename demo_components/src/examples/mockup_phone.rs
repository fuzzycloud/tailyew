use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <MockupPhone class="max-w-full">
        <MockupPhoneCamera />
        <MockupPhoneDisplay class="bg-base-200">
        <div class="p-8 min-h-80 flex items-center justify-center">{"Your mobile interface"}</div>
        </MockupPhoneDisplay>
        </MockupPhone>
    }
}
