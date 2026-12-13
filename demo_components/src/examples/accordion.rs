use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <div class="w-full space-y-2">
        <Accordion name="shipping-faq" title="Does it work with Rust?" class="bg-base-200">
        <p>{"Yes. The wrappers are written in Rust and render through Yew."}</p>
        </Accordion>
        <Accordion name="shipping-faq" title="Where does the styling come from?" class="bg-base-200">
        <p>{"DaisyUI 5 and your generated Tailwind stylesheet."}</p>
        </Accordion>
        </div>
    }
}
