use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let selected = use_state(|| None);
    let onchange = {
        let selected = selected.clone();
        Callback::from(move |value| selected.set(value))
    };
    html! {
        <div class="space-y-4">
        <Filter name="project-filter" options={vec!["All".into(),"Rust".into(),"Web".into()]} value={*selected} {onchange} />
        <p role="status">{format!("Selected: {}", selected.map(|i| ["All","Rust","Web"][i]).unwrap_or("none"))}</p>
        </div>
    }
}
