use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let enabled = use_state(|| false);
    let onchange = {
        let enabled = enabled.clone();
        Callback::from(move |event: Event| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                enabled.set(input.checked());
            }
        })
    };
    html! {
        <div class="space-y-4">
        <label class="flex gap-3 items-center">
        <ThemeController theme="dark" aria_label="Use dark theme" checked={*enabled} {onchange} />{"Use dark theme"}</label>
        <p>{"The dark theme must be included in your stylesheet. Uncheck to restore the page theme."}</p>
        </div>
    }
}
