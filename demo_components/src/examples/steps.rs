use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Steps class="w-full">
        <Step variants={vec![StepVariant::Primary]}>{"Create"}</Step>
        <Step variants={vec![StepVariant::Primary]}>{"Build"}</Step>
        <Step>{"Publish"}</Step>
        </Steps>
    }
}
