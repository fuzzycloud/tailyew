use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <div class="space-y-6 w-full max-w-sm">
        <div>
        <Label html_for="label-name">{"Your name"}</Label>
        <TextInput id="label-name" placeholder="Name" class="w-full" />
        </div>
        <FloatingLabel>
        <span>{"Email address"}</span>
        <TextInput input_type={TextInputTypes::Email} placeholder="you@example.com" aria_label="Email address" class="w-full" />
        </FloatingLabel>
        </div>
    }
}
