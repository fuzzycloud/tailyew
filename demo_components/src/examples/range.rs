use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let value = use_state(|| 40.0);
    let oninput = {
        let value = value.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                value.set(input.value_as_number());
            }
        })
    };
    html! {
        <div class="w-full max-w-sm space-y-4">
        <label for="volume">{"Volume"}</label>
        <Range id="volume" value={*value} min={0.0} max={100.0} step={5.0} color={Color::Primary} {oninput} />
        <p role="status">{format!("Volume: {}", *value)}</p>
        </div>
    }
}
