use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let value = use_state(|| 70.0);
    let onclick = {
        let value = value.clone();
        Callback::from(move |_| value.set(if *value >= 100.0 { 0.0 } else { *value + 10.0 }))
    };
    html! {
        <>
        <RadialProgress value={*value} aria_label="Project completion" class="text-primary" />
        <Button text="Advance progress" {onclick} />
        </>
    }
}
