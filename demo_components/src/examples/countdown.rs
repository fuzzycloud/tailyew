use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let value = use_state(|| 10u16);
    let tick = {
        let value = value.clone();
        Callback::from(move |_| value.set(value.saturating_sub(1)))
    };
    let reset = {
        let value = value.clone();
        Callback::from(move |_| value.set(10))
    };
    html! {
        <>
        <Countdown value={*value} live=true class="font-mono text-5xl" />
        <Button text="Count down" onclick={tick} />
        <Button text="Reset counter" onclick={reset} />
        </>
    }
}
