use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let value = use_state(|| String::from("rust"));
    let onchange = {
        let value = value.clone();
        Callback::from(move |event: Event| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlSelectElement>() {
                value.set(input.value());
            }
        })
    };
    html! {
        <div class="space-y-4">
        <label for="language" class="block">{"Language"}</label>
        <Select id="language" name="language" value={(*value).clone()} {onchange} color={Color::Primary}>
        <option value="rust">{"Rust"}</option>
        <option value="typescript">{"TypeScript"}</option>
        <option value="fsharp">{"F#"}</option>
        </Select>
        <p role="status">{format!("Selected language: {}", *value)}</p>
        </div>
    }
}
