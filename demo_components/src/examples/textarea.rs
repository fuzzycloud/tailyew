use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let text = use_state(String::new);
    let oninput = {
        let text = text.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlTextAreaElement>() {
                text.set(input.value());
            }
        })
    };
    html! {
        <div class="space-y-4 w-full">
        <label for="project-notes" class="block">{"Project notes"}</label>
        <Textarea id="project-notes" name="notes" value={(*text).clone()} {oninput} placeholder="What are you building?" maxlength={240usize} color={Color::Primary} class="w-full" />
        <p role="status">{format!("{} / 240 characters", text.chars().count())}</p>
        </div>
    }
}
