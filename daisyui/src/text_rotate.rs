use yew::prelude::*;
/// Display 2–6 lines. Supply a complete accessible sentence through label.
#[derive(Clone, Properties, PartialEq)]
pub struct TextRotateProps {
    pub lines: Vec<AttrValue>,
    pub label: AttrValue,
    #[prop_or(10000)]
    pub duration_ms: u32,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(TextRotate)]
pub fn text_rotate(props: &TextRotateProps) -> Html {
    html! { <span aria-label={props.label.clone()} class={classes!("text-rotate", props.class.clone())} style={format!("--duration:{}ms;", props.duration_ms.max(1))}>
        <span aria-hidden="true">{for props.lines.iter().take(6).map(|line| html!{<span>{line.clone()}</span>})}</span>
    </span> }
}
