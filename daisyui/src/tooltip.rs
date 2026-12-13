use yew::prelude::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipPlacement {
    Top,
    Bottom,
    Left,
    Right,
}
impl TooltipPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "tooltip-top",
            Self::Bottom => "tooltip-bottom",
            Self::Left => "tooltip-left",
            Self::Right => "tooltip-right",
        }
    }
}
#[derive(Clone, Properties, PartialEq)]
pub struct TooltipProps {
    pub children: Html,
    pub text: AttrValue,
    #[prop_or_default]
    pub placement: Option<TooltipPlacement>,
    #[prop_or_default]
    pub open: bool,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(Tooltip)]
pub fn tooltip(props: &TooltipProps) -> Html {
    html! { <div data-tip={props.text.clone()} class={classes!("tooltip", props.placement.map(TooltipPlacement::as_str), props.open.then_some("tooltip-open"), props.class.clone())}>{props.children.clone()}</div> }
}
