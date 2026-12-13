use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let checked = use_state(|| false);
    let onchange = {
        let checked = checked.clone();
        Callback::from(move |event: Event| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                checked.set(input.checked());
            }
        })
    };
    html! {
        <div class="space-y-4">
        <label class="flex items-center gap-3">
        <Checkbox checked={*checked} {onchange} color={Color::Primary} />{"Email me build updates"}</label>
        <p role="status">{if *checked {"Updates enabled"} else {"Updates disabled"}}</p>
        <label class="flex items-center gap-3">
        <Checkbox indeterminate=true />{"Some items selected"}</label>
        <label class="flex items-center gap-3">
        <Checkbox disabled=true />{"Unavailable"}</label>
        </div>
    }
}
