use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Indicator>
        <IndicatorItem variants={vec![IndicatorItemVariant::Top, IndicatorItemVariant::End]}>
        <Badge color={Color::Primary} aria_label="3 unread messages">{"3"}</Badge>
        </IndicatorItem>
        <div class="bg-base-200 rounded-box p-10">{"Your inbox"}</div>
        </Indicator>
    }
}
