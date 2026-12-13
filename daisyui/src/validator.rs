pub use crate::text_input::TextInputProps as ValidatorProps;
use yew::prelude::*;

/// TextInput with native DaisyUI validation styling. Supply native constraints and a linked hint.
#[function_component(Validator)]
pub fn validator(props: &ValidatorProps) -> Html {
    let mut props = props.clone();
    props.validator = true;
    html! { <crate::text_input::TextInput ..props /> }
}
styled_component!(ValidatorHint, ValidatorHintProps, validator_hint, p, "validator-hint", ValidatorHintVariant { Default => "" });
