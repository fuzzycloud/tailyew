use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let code = use_state(String::new);
    let oninput = {
        let code = code.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                code.set(input.value());
            }
        })
    };
    html! {
        <div class="space-y-5">
        <Otp length={6usize} value={(*code).clone()} {oninput} color={Color::Primary} required=true />
        <p role="status">{format!("{} of 6 digits entered", code.len())}</p>
        </div>
    }
}
