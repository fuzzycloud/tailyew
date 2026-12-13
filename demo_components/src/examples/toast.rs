use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let visible = use_state(|| false);
    let show = {
        let visible = visible.clone();
        Callback::from(move |_| visible.set(true))
    };
    let onclose = {
        let visible = visible.clone();
        Callback::from(move |_| visible.set(false))
    };
    html! {
        <div class="w-full min-h-48 relative">
        <Button text="Show notification" onclick={show} />{if *visible {html!{<Toast class="absolute" variants={vec![ToastVariant::End,ToastVariant::Bottom]}>
        <Alert color={AlertColor::Success} dismissible=true {onclose}>
        <span>{"Project saved."}</span>
        </Alert>
        </Toast>}} else {Html::default()}}</div>
    }
}
