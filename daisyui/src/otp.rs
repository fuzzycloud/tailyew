use crate::{Color, Size};
use yew::prelude::*;

/// A single native input supports typing, paste, autofill, and mobile numeric keyboards.
#[derive(Clone, Properties, PartialEq)]
pub struct OtpProps {
    #[prop_or(6)]
    pub length: usize,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub joined: bool,
    #[prop_or_default]
    pub required: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub color: Option<Color>,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or(AttrValue::from("Verification code"))]
    pub aria_label: AttrValue,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub oninput: Callback<InputEvent>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(Otp)]
pub fn otp(props: &OtpProps) -> Html {
    let length = props.length.clamp(4, 6);
    html! { <label class={classes!("otp", props.color.map(Color::otp), props.size.map(Size::otp), props.joined.then_some("otp-joined"), props.class.clone())}>
        {for (0..length).map(|i| html! {<span key={i} aria-hidden="true" />})}
        <input ref={props.node_ref.clone()} type="text" inputmode="numeric" autocomplete="one-time-code"
            id={props.id.clone()} name={props.name.clone()} value={props.value.clone()}
            maxlength={length.to_string()} pattern={format!("[0-9]{{{length}}}")} required={props.required} disabled={props.disabled}
            aria-label={props.aria_label.clone()} aria-describedby={props.describedby.clone()} oninput={props.oninput.clone()} />
    </label> }
}
