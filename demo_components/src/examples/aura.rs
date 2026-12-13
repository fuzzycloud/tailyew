use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Aura variants={vec![AuraVariant::Glow]} class="rounded-box">
        <div class="rounded-box bg-base-100 p-8">
        <h3 class="font-bold">{"One important thing"}</h3>
        <p>{"A quiet highlight around your content."}</p>
        </div>
        </Aura>
    }
}
