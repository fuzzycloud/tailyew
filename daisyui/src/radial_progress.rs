use yew::prelude::*;

#[derive(Clone, Properties, PartialEq)]
pub struct RadialProgressProps {
    pub value: f64,
    pub aria_label: AttrValue,
    #[prop_or_default]
    pub size: Option<AttrValue>,
    #[prop_or_default]
    pub thickness: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub children: Html,
}
#[function_component(RadialProgress)]
pub fn radial_progress(props: &RadialProgressProps) -> Html {
    let value = crate::progress::finite_progress(props.value, 100.0);
    let mut style = format!("--value:{value};");
    if let Some(size) = &props.size {
        style.push_str(&format!("--size:{size};"));
    }
    if let Some(thickness) = &props.thickness {
        style.push_str(&format!("--thickness:{thickness};"));
    }
    html! { <div class={classes!("radial-progress", props.class.clone())} {style} role="progressbar"
        aria-label={props.aria_label.clone()} aria-valuemin="0" aria-valuemax="100" aria-valuenow={value.to_string()}>
        {if props.children == Html::default() { html!{ {format!("{value}%")} } } else { props.children.clone() }}
    </div> }
}
