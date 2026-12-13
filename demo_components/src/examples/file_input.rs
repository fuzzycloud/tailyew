use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let message = use_state(|| String::from("No file selected"));
    let onchange = {
        let message = message.clone();
        Callback::from(move |event: Event| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                let count = input.files().map(|files| files.length()).unwrap_or(0);
                message.set(format!("{count} file(s) selected"));
            }
        })
    };
    html! {
        <div class="space-y-3">
        <label for="attachments" class="block">{"Attachments"}</label>
        <FileInput id="attachments" name="attachments" accept=".txt,.md,.pdf" multiple=true color={Color::Primary} {onchange} />
        <p role="status">{(*message).clone()}</p>
        </div>
    }
}
