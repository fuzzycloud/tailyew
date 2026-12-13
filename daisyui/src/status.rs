use crate::{Color, Size};
use yew::prelude::*;

#[derive(Clone, Properties, PartialEq)]
pub struct StatusProps {
    pub label: AttrValue,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(Status)]
pub fn status(props: &StatusProps) -> Html {
    html! { <span role="img" aria-label={props.label.clone()} class={classes!("status", props.color.map(Color::status), props.size.map(Size::status), props.class.clone())} /> }
}
