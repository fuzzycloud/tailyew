use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let selected = use_state(|| String::from("2026-12-13"));
    let onvalue = {
        let selected = selected.clone();
        Callback::from(move |value| selected.set(value))
    };
    html! { <div class="space-y-4">
    <Calendar value={(*selected).clone()} {onvalue} min="2026-01-01" max="2027-12-31" />
    <p role="status">{format!("Selected date: {}", *selected)}</p>
    </div> }
}
