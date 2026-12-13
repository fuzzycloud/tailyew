use yew::prelude::*;

#[derive(PartialEq, Clone)]
pub enum TextInputTypes {
    Text,
    Number,
    Email,
    Password,
}

impl TextInputTypes {
    pub fn as_str(&self) -> &'static str {
        match self {
            TextInputTypes::Text => "text",
            TextInputTypes::Email => "email",
            TextInputTypes::Number => "number",
            TextInputTypes::Password => "password",
        }
    }
}

/// Supports both controlled (`value`) and uncontrolled (omit `value`) inputs.
/// Associate a visible label via `id`; use `describedby` for help/error text.
#[derive(Clone, Properties, PartialEq)]
pub struct TextInputProps {
    #[prop_or(TextInputTypes::Text)]
    pub input_type: TextInputTypes,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub oninput: Callback<InputEvent>,
    #[prop_or_default]
    pub onchange: Callback<Event>,
    #[prop_or_default]
    pub onblur: Callback<FocusEvent>,
    #[prop_or_default]
    pub name: AttrValue,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub autocomplete: Option<AttrValue>,
    #[prop_or_default]
    pub color: Option<crate::Color>,
    #[prop_or_default]
    pub size: Option<crate::Size>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub readonly: bool,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub minlength: Option<usize>,
    #[prop_or_default]
    pub maxlength: Option<usize>,
    #[prop_or_default]
    pub min: Option<AttrValue>,
    #[prop_or_default]
    pub max: Option<AttrValue>,
    #[prop_or_default]
    pub step: Option<AttrValue>,
    #[prop_or_default]
    pub pattern: Option<AttrValue>,
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or_default]
    pub ghost: bool,
    #[prop_or_default]
    pub validator: bool,
}
#[function_component(TextInput)]
pub fn text_input(props: &TextInputProps) -> Html {
    html! {
        <input ref={props.node_ref.clone()} id={props.id.clone()} name={props.name.clone()}
            type={props.input_type.as_str()} value={props.value.clone()}
            placeholder={props.placeholder.clone()} autocomplete={props.autocomplete.clone()}
            disabled={props.disabled} readonly={props.readonly} required={props.required}
            aria-invalid={props.invalid.to_string()} aria-label={props.aria_label.clone()}
            aria-describedby={props.describedby.clone()}
            minlength={props.minlength.map(|v| v.to_string())} maxlength={props.maxlength.map(|v| v.to_string())}
            min={props.min.clone()} max={props.max.clone()} step={props.step.clone()} pattern={props.pattern.clone()}
            oninput={props.oninput.clone()} onchange={props.onchange.clone()} onblur={props.onblur.clone()}
            class={classes!("input", props.color.map(crate::Color::input), props.size.map(crate::Size::input), props.ghost.then_some("input-ghost"), props.validator.then_some("validator"), props.class.clone())} />
    }
}
