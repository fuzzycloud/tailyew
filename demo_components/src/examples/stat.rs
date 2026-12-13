use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Stats class="bg-base-200 rounded-box w-full" variants={vec![StatsVariant::Vertical]}>
        <Stat>
        <StatTitle>{"Components"}</StatTitle>
        <StatValue>{"68"}</StatValue>
        <StatDesc>{"DaisyUI 5.8.3 families"}</StatDesc>
        </Stat>
        <Stat>
        <StatTitle>{"Build status"}</StatTitle>
        <StatValue class="text-success">{"Passing"}</StatValue>
        <StatDesc>{"Tests run before deployment"}</StatDesc>
        </Stat>
        </Stats>
    }
}
