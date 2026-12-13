use crate::{Color, Size};
use yew::prelude::*;

/// Native file picker. Read files through the change event or node_ref; a file value cannot be controlled.
#[derive(Clone, Properties, PartialEq)]
pub struct FileInputProps {
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub accept: Option<AttrValue>,
    #[prop_or_default]
    pub multiple: bool,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub ghost: bool,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onchange: Callback<Event>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(FileInput)]
pub fn file_input(props: &FileInputProps) -> Html {
    html! { <input type="file" ref={props.node_ref.clone()} id={props.id.clone()} name={props.name.clone()}
    accept={props.accept.clone()} multiple={props.multiple} required={props.required} disabled={props.disabled}
    aria-label={props.aria_label.clone()} aria-describedby={props.describedby.clone()} onchange={props.onchange.clone()}
    class={classes!("file-input", props.color.map(Color::file_input), props.size.map(Size::file_input), props.ghost.then_some("file-input-ghost"), props.class.clone())} /> }
}
