use yew::prelude::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwapStyle {
    Rotate,
    Flip,
}
#[derive(Clone, Properties, PartialEq)]
pub struct SwapProps {
    pub on: Html,
    pub off: Html,
    pub aria_label: AttrValue,
    #[prop_or_default]
    pub checked: Option<bool>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub style: Option<SwapStyle>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onchange: Callback<Event>,
}
#[function_component(Swap)]
pub fn swap(props: &SwapProps) -> Html {
    html! { <label class={classes!("swap", props.style.map(|s| match s { SwapStyle::Rotate => "swap-rotate", SwapStyle::Flip => "swap-flip" }), props.class.clone())}>
        {crate::component::optional_checked(html! { <input type="checkbox" aria-label={props.aria_label.clone()} checked={props.checked.unwrap_or(false)} disabled={props.disabled} onchange={props.onchange.clone()} /> }, props.checked)}
        <span class="swap-on" aria-hidden="true">{props.on.clone()}</span><span class="swap-off" aria-hidden="true">{props.off.clone()}</span>
    </label> }
}
