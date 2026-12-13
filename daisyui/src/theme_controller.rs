use yew::prelude::*;
/// Native theme controller. Include the target theme in the generated DaisyUI CSS.
#[derive(Clone, Properties, PartialEq)]
pub struct ThemeControllerProps {
    pub theme: AttrValue,
    pub aria_label: AttrValue,
    #[prop_or_default]
    pub checked: Option<bool>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onchange: Callback<Event>,
}
#[function_component(ThemeController)]
pub fn theme_controller(props: &ThemeControllerProps) -> Html {
    crate::component::optional_checked(
        html! { <input type="checkbox" class={classes!("theme-controller", "toggle", props.class.clone())} value={props.theme.clone()}
        checked={props.checked.unwrap_or(false)} disabled={props.disabled} aria-label={props.aria_label.clone()} onchange={props.onchange.clone()} /> },
        props.checked,
    )
}
