use yew::prelude::*;

#[derive(Clone, Properties, PartialEq)]
pub struct LinkProps {
    pub children: Html,
    pub href: AttrValue,
    #[prop_or_default]
    pub color: Option<crate::Color>,
    #[prop_or_default]
    pub hover: bool,
    #[prop_or_default]
    pub new_tab: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub current: Option<AttrValue>,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
}
#[function_component(Link)]
pub fn link(props: &LinkProps) -> Html {
    let color = props.color.map(|c| match c {
        crate::Color::Neutral => "link-neutral",
        crate::Color::Primary => "link-primary",
        crate::Color::Secondary => "link-secondary",
        crate::Color::Accent => "link-accent",
        crate::Color::Info => "link-info",
        crate::Color::Success => "link-success",
        crate::Color::Warning => "link-warning",
        crate::Color::Error => "link-error",
    });
    html! { <a href={props.href.clone()} target={props.new_tab.then_some("_blank")} rel={props.new_tab.then_some("noopener noreferrer")}
    aria-label={props.aria_label.clone()} aria-current={props.current.clone()} onclick={props.onclick.clone()}
    class={classes!("link", color, props.hover.then_some("link-hover"), props.class.clone())}>{props.children.clone()}</a> }
}
