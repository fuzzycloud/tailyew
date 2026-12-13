use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let rating = use_state(|| 3.5);
    let onchange = {
        let rating = rating.clone();
        Callback::from(move |value| rating.set(value))
    };
    html! {
        <div class="space-y-5">
        <Rating name="project-rating" value={*rating} half=true {onchange} aria_label="Rate this project" />
        <p role="status">{format!("Your rating: {} out of 5", *rating)}</p>
        <Rating name="readonly-rating" value={4.0} readonly=true aria_label="Community rating" />
        </div>
    }
}
