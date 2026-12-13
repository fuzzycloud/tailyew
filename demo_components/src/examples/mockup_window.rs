use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <MockupWindow class="border border-base-300 w-full">
        <div class="bg-base-200 p-12 text-center">{"A desktop application preview"}</div>
        </MockupWindow>
    }
}
