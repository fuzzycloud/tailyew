use yew::prelude::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownPlacement {
    Start,
    Center,
    End,
    Top,
    Bottom,
    Left,
    Right,
}
impl DropdownPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "dropdown-start",
            Self::Center => "dropdown-center",
            Self::End => "dropdown-end",
            Self::Top => "dropdown-top",
            Self::Bottom => "dropdown-bottom",
            Self::Left => "dropdown-left",
            Self::Right => "dropdown-right",
        }
    }
}
#[derive(Clone, Properties, PartialEq)]
pub struct DropdownProps {
    pub children: Html,
    #[prop_or_default]
    pub placement: Option<DropdownPlacement>,
    #[prop_or_default]
    pub open: Option<bool>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub ontoggle: Callback<Event>,
}
#[function_component(Dropdown)]
pub fn dropdown(props: &DropdownProps) -> Html {
    html! { <details open={props.open.unwrap_or(false)} ontoggle={props.ontoggle.clone()} class={classes!("dropdown", props.placement.map(DropdownPlacement::as_str), props.class.clone())}>{props.children.clone()}</details> }
}
styled_component!(DropdownTrigger, DropdownTriggerProps, dropdown_trigger, summary, "btn", DropdownTriggerVariant { Default => "" });
styled_component!(DropdownContent, DropdownContentProps, dropdown_content, ul, "dropdown-content", DropdownContentVariant { Default => "" });
