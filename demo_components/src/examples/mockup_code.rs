use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <MockupCode class="w-full">
        <pre data-prefix="$">
        <code>{"cargo add yew"}</code>
        </pre>
        <pre data-prefix=">">
        <code>{"Building your next project…"}</code>
        </pre>
        <pre data-prefix="✓" class="text-success">
        <code>{"Ready"}</code>
        </pre>
        </MockupCode>
    }
}
