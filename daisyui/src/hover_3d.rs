use yew::prelude::*;
/// Supply exactly one noninteractive content element; eight pointer zones are generated.
#[derive(Clone, Properties, PartialEq)]
pub struct Hover3dProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(Hover3d)]
pub fn hover_3d(props: &Hover3dProps) -> Html {
    html! { <div class={classes!("hover-3d", props.class.clone())}>{props.children.clone()}{for (0..8).map(|i| html!{<div key={i} aria-hidden="true" />})}</div> }
}
