use yew::prelude::*;

/// Displays a caller-owned counter, clamped to DaisyUI's 0..=999 range.
/// It does not create an interval or choose a time zone.
#[derive(Clone, Properties, PartialEq)]
pub struct CountdownProps {
    pub value: u16,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub live: bool,
}
#[function_component(Countdown)]
pub fn countdown(props: &CountdownProps) -> Html {
    let value = props.value.min(999).to_string();
    html! { <span class={classes!("countdown", props.class.clone())} aria-live={if props.live {"polite"} else {"off"}} aria-label={value.clone()}>
        <span aria-hidden="true" style={format!("--value:{value};")}>{value}</span>
    </span> }
}
