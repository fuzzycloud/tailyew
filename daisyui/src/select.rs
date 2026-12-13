use crate::{Color, Size};
use yew::prelude::*;

#[derive(Clone, Properties, PartialEq)]
pub struct SelectProps {
    #[prop_or_default]
    pub children: Html,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub autocomplete: Option<AttrValue>,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub ghost: bool,
    #[prop_or_default]
    pub validator: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub oninput: Callback<InputEvent>,
    #[prop_or_default]
    pub onchange: Callback<Event>,
    #[prop_or_default]
    pub onblur: Callback<FocusEvent>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(Select)]
pub fn select(props: &SelectProps) -> Html {
    let node_ref = props.node_ref.clone();
    use_effect_with(
        (props.value.clone(), props.children.clone(), node_ref),
        |(value, _, node_ref)| {
            if let (Some(value), Some(select)) =
                (value, node_ref.cast::<web_sys::HtmlSelectElement>())
            {
                select.set_value(value);
            }
            || ()
        },
    );
    html! {
        <select ref={props.node_ref.clone()} id={props.id.clone()} name={props.name.clone()}
            value={props.value.clone()} placeholder={props.placeholder.clone()} autocomplete={props.autocomplete.clone()}
            disabled={props.disabled} required={props.required} aria-invalid={props.invalid.to_string()}
            aria-label={props.aria_label.clone()} aria-describedby={props.describedby.clone()}
            oninput={props.oninput.clone()} onchange={props.onchange.clone()} onblur={props.onblur.clone()}
            class={classes!("select", props.color.map(Color::select), props.size.map(Size::select), props.ghost.then_some("select-ghost"), props.validator.then_some("validator"), props.class.clone())}
        >{props.children.clone()}</select>
    }
}
