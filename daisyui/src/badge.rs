use crate::{Color, Size};
use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeStyle {
    Outline,
    Dash,
    Soft,
    Ghost,
}
impl BadgeStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Outline => "badge-outline",
            Self::Dash => "badge-dash",
            Self::Soft => "badge-soft",
            Self::Ghost => "badge-ghost",
        }
    }
}
/// Inline, non-interactive status or category label.
#[derive(Properties, PartialEq)]
pub struct BadgeProps {
    pub children: Html,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub style: Option<BadgeStyle>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
}
#[function_component(Badge)]
pub fn badge(props: &BadgeProps) -> Html {
    html! {
        <span aria-label={props.aria_label.clone()} class={classes!("badge", props.color.map(Color::badge), props.size.map(Size::badge), props.style.map(BadgeStyle::as_str), props.class.clone())}>
            {props.children.clone()}
        </span>
    }
}
