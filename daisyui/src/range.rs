use crate::{Color, Size};
use yew::prelude::*;

#[derive(Clone, Properties, PartialEq)]
pub struct RangeProps {
    #[prop_or_default]
    pub value: Option<f64>,
    #[prop_or(0.0)]
    pub min: f64,
    #[prop_or(100.0)]
    pub max: f64,
    #[prop_or(1.0)]
    pub step: f64,
    #[prop_or_default]
    pub vertical: bool,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub oninput: Callback<InputEvent>,
    #[prop_or_default]
    pub onchange: Callback<Event>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(Range)]
pub fn range(props: &RangeProps) -> Html {
    html! { <input ref={props.node_ref.clone()} type="range" id={props.id.clone()} name={props.name.clone()}
    value={props.value.map(|v| v.to_string())} min={props.min.to_string()} max={props.max.to_string()} step={props.step.to_string()}
    disabled={props.disabled} aria-label={props.aria_label.clone()} aria-describedby={props.describedby.clone()}
    oninput={props.oninput.clone()} onchange={props.onchange.clone()}
    class={classes!("range", props.color.map(Color::range), props.size.map(Size::range), props.vertical.then_some("range-vertical"), props.class.clone())} /> }
}
