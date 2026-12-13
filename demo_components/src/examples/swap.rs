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
        <>
        <Swap on={html!{"Sound on"}} off={html!{"Sound off"}} checked={*enabled} {onchange} aria_label="Enable sound" style={SwapStyle::Rotate} class="text-xl" />
        <p role="status">{if *enabled {"Sound enabled"} else {"Sound disabled"}}</p>
        </>
    }
}
