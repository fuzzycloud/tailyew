use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertColor {
    Info,
    Success,
    Warning,
    Error,
}
impl AlertColor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "alert-info",
            Self::Success => "alert-success",
            Self::Warning => "alert-warning",
            Self::Error => "alert-error",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertStyle {
    Outline,
    Dash,
    Soft,
}
impl AlertStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Outline => "alert-outline",
            Self::Dash => "alert-dash",
            Self::Soft => "alert-soft",
        }
    }
}
/// A live message. Use `urgent` for errors that require immediate attention.
/// Dismissal is controlled by the parent through `onclose`.
#[derive(Properties, PartialEq)]
pub struct AlertProps {
    pub children: Html,
    #[prop_or_default]
    pub color: Option<AlertColor>,
    #[prop_or_default]
    pub style: Option<AlertStyle>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub urgent: bool,
    #[prop_or_default]
    pub dismissible: bool,
    #[prop_or_default]
    pub onclose: Callback<MouseEvent>,
    #[prop_or(AttrValue::from("Dismiss notification"))]
    pub close_label: AttrValue,
}
#[function_component(Alert)]
pub fn alert(props: &AlertProps) -> Html {
    html! {
        <div role={if props.urgent { "alert" } else { "status" }}
            class={classes!("alert", props.color.map(AlertColor::as_str), props.style.map(AlertStyle::as_str), props.class.clone())}>
            {props.children.clone()}
            {if props.dismissible { html! {
                <button type="button" class="btn btn-ghost btn-sm" aria-label={props.close_label.clone()} onclick={props.onclose.clone()}>{"×"}</button>
            }} else { Html::default() }}
        </div>
    }
}
