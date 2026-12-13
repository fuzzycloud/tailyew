use yew::prelude::*;
styled_component!(Megamenu, MegamenuProps, megamenu, nav, "megamenu", MegamenuVariant {
    Wide => "megamenu-wide", Full => "megamenu-full", Vertical => "megamenu-vertical",
    ExtraSmall => "megamenu-xs", Small => "megamenu-sm", Medium => "megamenu-md", Large => "megamenu-lg", ExtraLarge => "megamenu-xl"
});
#[derive(Clone, Properties, PartialEq)]
pub struct MegamenuTriggerProps {
    pub target: AttrValue,
    pub children: Html,
}
#[function_component(MegamenuTrigger)]
pub fn megamenu_trigger(props: &MegamenuTriggerProps) -> Html {
    html! { <button type="button" popovertarget={props.target.clone()}>{props.children.clone()}</button> }
}
#[derive(Clone, Properties, PartialEq)]
pub struct MegamenuContentProps {
    pub id: AttrValue,
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(MegamenuContent)]
pub fn megamenu_content(props: &MegamenuContentProps) -> Html {
    html! { <div id={props.id.clone()} popover="auto" class={classes!("bg-base-100", "border", "border-base-300", "rounded-box", "p-4", props.class.clone())}>{props.children.clone()}</div> }
}
styled_component!(MegamenuIndicator, MegamenuIndicatorProps, megamenu_indicator, span, "megamenu-active", MegamenuIndicatorVariant { Default => "" });
