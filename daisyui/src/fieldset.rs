use yew::prelude::*;

#[derive(Clone, Properties, PartialEq)]
pub struct FieldsetProps {
    pub children: Html,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub id: Option<AttrValue>,
}
#[function_component(Fieldset)]
pub fn fieldset(props: &FieldsetProps) -> Html {
    html! { <fieldset disabled={props.disabled} id={props.id.clone()} class={classes!("fieldset", props.class.clone())}>{props.children.clone()}</fieldset> }
}
styled_component!(FieldsetLegend, FieldsetLegendProps, fieldset_legend, legend, "fieldset-legend", FieldsetLegendVariant { Default => "" });
