use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <>
        <Badge color={Color::Success} style={BadgeStyle::Soft}>{"Published"}</Badge>
        <Badge color={Color::Warning} style={BadgeStyle::Outline}>{"In review"}</Badge>
        <Badge color={Color::Error}>{"Needs attention"}</Badge>
        <Badge size={Size::ExtraLarge} color={Color::Primary}>{"Extra large"}</Badge>
        </>
    }
}
