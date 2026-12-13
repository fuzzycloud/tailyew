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
        <Toggle checked={*enabled} {onchange} color={Color::Primary} />{"Enable automatic builds"}</label>
        <p role="status">{if *enabled {"Automatic builds enabled"} else {"Automatic builds disabled"}}</p>
        <label class="flex gap-3 items-center">
        <Toggle disabled=true />{"Unavailable option"}</label>
        </div>
    }
}
