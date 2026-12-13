use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Stack class="w-64">
        <div class="card bg-primary text-primary-content p-10">{"First layer"}</div>
        <div class="card bg-secondary text-secondary-content p-10">{"Second layer"}</div>
        <div class="card bg-accent text-accent-content p-10">{"Third layer"}</div>
        </Stack>
    }
}
