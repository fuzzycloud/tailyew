use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <TextRotate lines={vec!["Build".into(),"Test".into(),"Deploy".into()]} label="Build, test, and deploy" class="text-3xl font-bold" />
    }
}
