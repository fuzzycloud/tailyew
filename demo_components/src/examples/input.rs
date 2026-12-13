use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let name = use_state(String::new);
    let oninput = {
        let name = name.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                name.set(input.value());
            }
        })
    };
    html! {
        <div class="space-y-4 w-full">
        <div class="input-demo">
        <label for="display-name">{"Display name"}</label>
        <TextInput id="display-name" name="display_name" value={(*name).clone()} {oninput} placeholder="Ada Lovelace" describedby="name-help" />
        <p id="name-help">{"Shown on your public profile."}</p>
        <p role="status">{if name.is_empty() {"Your preview will appear here.".into()} else {format!("Hello, {}!", *name)}}</p>
        </div>
        <TextInput aria_label="Disabled input" disabled=true placeholder="Disabled" />
        <TextInput aria_label="Read-only input" readonly=true value="Read only" />
        <div class="input-demo">
        <label for="email">{"Email address"}</label>
        <TextInput id="email" input_type={TextInputTypes::Email} required=true invalid=true color={Color::Error} describedby="email-error" />
        <p id="email-error">{"Enter a valid email address."}</p>
        </div>
        </div>
    }
}
