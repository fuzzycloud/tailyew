use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Footer variants={vec![FooterVariant::Horizontal]} class="bg-base-200 rounded-box p-8 w-full">
        <nav>
        <FooterTitle>{"Project"}</FooterTitle>
        <a class="link link-hover" href="#/components">{"Components"}</a>
        <a class="link link-hover" href="#/getting-started">{"Get started"}</a>
        </nav>
        <nav>
        <FooterTitle>{"People"}</FooterTitle>
        <a class="link link-hover" href="https://fuzzycloud.in/">{"Fuzzy Cloud"}</a>
        <a class="link link-hover" href="https://kunjan.in/">{"Kunjan Dalal"}</a>
        </nav>
        </Footer>
    }
}
