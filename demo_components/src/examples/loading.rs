use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <>
        <Loading label="Loading projects" />
        <Loading style={LoadingStyle::Dots} size={Size::Large} label="Loading messages" />
        <Loading style={LoadingStyle::Ring} size={Size::ExtraLarge} label="Preparing preview" />
        <Loading style={LoadingStyle::Bars} label="Uploading attachment" />
        </>
    }
}
