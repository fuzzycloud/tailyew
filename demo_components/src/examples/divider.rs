use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <div class="w-full">
        <p>{"Continue with your existing account"}</p>
        <Divider variants={vec![DividerVariant::Primary]}>{"or"}</Divider>
        <p>{"Create a new workspace"}</p>
        </div>
    }
}
