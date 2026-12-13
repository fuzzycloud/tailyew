use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let value = use_state(|| 35.0);
    let onclick = {
        let value = value.clone();
        Callback::from(move |_| value.set(if *value >= 100.0 { 0.0 } else { *value + 5.0 }))
    };
    html! {
        <div class="w-full space-y-5">
        <Progress value={*value} max={100.0} color={Color::Primary} aria_label="Upload progress" class="w-full" />
        <p role="status">{format!("Upload: {}%", *value)}</p>
        <Button text="Advance upload" {onclick} />
        <Progress aria_label="Waiting for server" class="w-full" />
        </div>
    }
}
