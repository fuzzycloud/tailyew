use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <>
        <Link href="https://fuzzycloud.in/" color={Color::Primary}>{"Fuzzy Cloud"}</Link>
        <Link href="https://kunjan.in/" hover=true>{"Kunjan Dalal"}</Link>
        <Link href="https://github.com/fuzzycloud/tailyew" new_tab=true>{"Source repository (new tab)"}</Link>
        </>
    }
}
