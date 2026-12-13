use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let visible = use_state(|| true);
    let onclose = {
        let visible = visible.clone();
        Callback::from(move |_| visible.set(false))
    };
    let restore = {
        let visible = visible.clone();
        Callback::from(move |_| visible.set(true))
    };
    html! {
        <div class="w-full space-y-4">{if *visible {html!{<Alert color={AlertColor::Success} dismissible=true {onclose}>
        <span>{"Your changes have been saved."}</span>
        </Alert>}} else {html!{<p role="status">{"Notification dismissed."}</p>}}}<Button text="Restore notification" onclick={restore} />
        <Alert color={AlertColor::Info} style={AlertStyle::Soft}>
        <span>{"Your next build will use these settings."}</span>
        </Alert>
        <Alert color={AlertColor::Error} urgent=true>
        <span>{"Unable to save. Check your connection and retry."}</span>
        </Alert>
        </div>
    }
}
