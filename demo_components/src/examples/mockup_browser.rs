use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <MockupBrowser class="border border-base-300 w-full">
        <MockupBrowserToolbar>
        <div class="input">{"https://fuzzycloud.in"}</div>
        </MockupBrowserToolbar>
        <div class="bg-base-200 px-5 py-12 text-center">{"Your application preview"}</div>
        </MockupBrowser>
    }
}
