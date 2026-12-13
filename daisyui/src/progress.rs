use crate::Color;
use yew::prelude::*;

pub(crate) fn finite_progress(value: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, max)
    } else {
        0.0
    }
}
#[derive(Clone, Properties, PartialEq)]
pub struct ProgressProps {
    /// None renders a native indeterminate progress bar.
    #[prop_or_default]
    pub value: Option<f64>,
    #[prop_or(100.0)]
    pub max: f64,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub class: Classes,
    pub aria_label: AttrValue,
}
#[function_component(Progress)]
pub fn progress(props: &ProgressProps) -> Html {
    let max = if props.max.is_finite() && props.max > 0.0 {
        props.max
    } else {
        100.0
    };
    html! { <progress class={classes!("progress", props.color.map(Color::progress), props.class.clone())}
    value={props.value.map(|v| finite_progress(v, max).to_string())} max={max.to_string()} aria-label={props.aria_label.clone()} /> }
}
