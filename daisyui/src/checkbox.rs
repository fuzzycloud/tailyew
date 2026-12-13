//! Native checkbox control with typed visual variants and forwarded events.
use crate::{Color, Size};
use yew::prelude::*;

#[derive(Clone, Properties, PartialEq)]
pub struct CheckboxProps {
    #[prop_or_default]
    pub checked: Option<bool>,
    #[prop_or_default]
    pub indeterminate: bool,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or(AttrValue::from("on"))]
    pub value: AttrValue,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onchange: Callback<Event>,
    #[prop_or_default]
    pub onblur: Callback<FocusEvent>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(Checkbox)]
pub fn checkbox(props: &CheckboxProps) -> Html {
    let node_ref = props.node_ref.clone();
    use_effect_with(
        (props.indeterminate, props.checked, node_ref),
        |(indeterminate, _, node_ref)| {
            if let Some(input) = node_ref.cast::<web_sys::HtmlInputElement>() {
                input.set_indeterminate(*indeterminate);
            }
            || ()
        },
    );
    crate::component::optional_checked(
        html! {
            <input ref={props.node_ref.clone()} type="checkbox" id={props.id.clone()} name={props.name.clone()}
                value={props.value.clone()} checked={props.checked.unwrap_or(false)} disabled={props.disabled} required={props.required}
                aria-label={props.aria_label.clone()} aria-describedby={props.describedby.clone()}
                onchange={props.onchange.clone()} onblur={props.onblur.clone()}
                class={classes!("checkbox", props.color.map(Color::checkbox), props.size.map(Size::checkbox), props.class.clone())} />
        },
        props.checked,
    )
}
