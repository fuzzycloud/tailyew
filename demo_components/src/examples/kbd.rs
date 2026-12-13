use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <p class="flex gap-2 items-center">{"Press"}<Kbd variants={vec![KbdVariant::Small]}>{"Ctrl"}</Kbd>{"+"}<Kbd variants={vec![KbdVariant::Small]}>{"K"}</Kbd>{"in your application’s shortcut hints."}</p>
    }
}
