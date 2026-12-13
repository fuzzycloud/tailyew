use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Hero class="bg-base-200 rounded-box py-10">
        <HeroContent class="text-center">
        <div class="max-w-sm">
        <h3 class="text-3xl font-bold">{"Start with a small idea."}</h3>
        <p class="py-4">{"Compose typed Rust components and keep your interface close to the browser."}</p>
        <a class="btn btn-primary" href="#/getting-started">{"Get started"}</a>
        </div>
        </HeroContent>
        </Hero>
    }
}
