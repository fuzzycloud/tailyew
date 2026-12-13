use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <form class="space-y-3 w-full max-w-sm">
        <label for="contact-email" class="block">{"Contact email"}</label>
        <Validator id="contact-email" name="email" input_type={TextInputTypes::Email} required=true placeholder="you@example.com" describedby="contact-email-hint" class="w-full" />
        <ValidatorHint id="contact-email-hint">{"Enter a valid email address."}</ValidatorHint>
        <Button text="Validate email" button_type={ButtonType::Submit} />
        </form>
    }
}
