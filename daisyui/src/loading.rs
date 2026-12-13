use crate::Size;
use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadingStyle {
    Spinner,
    Dots,
    Ring,
    Ball,
    Bars,
    Infinity,
}
impl LoadingStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Spinner => "loading-spinner",
            Self::Dots => "loading-dots",
            Self::Ring => "loading-ring",
            Self::Ball => "loading-ball",
            Self::Bars => "loading-bars",
            Self::Infinity => "loading-infinity",
        }
    }
}
#[derive(Clone, Properties, PartialEq)]
pub struct LoadingProps {
    #[prop_or(LoadingStyle::Spinner)]
    pub style: LoadingStyle,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or(AttrValue::from("Loading"))]
    pub label: AttrValue,
}
#[function_component(Loading)]
pub fn loading(props: &LoadingProps) -> Html {
    html! { <span role="status"><span aria-hidden="true" class={classes!("loading", props.style.as_str(), props.size.map(Size::loading), props.class.clone())} /><span class="sr-only">{props.label.clone()}</span></span> }
}
