use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Collapse style={CollapseStyle::Arrow} class="bg-base-200 w-full">
        <CollapseTitle>{"How do I use this component?"}</CollapseTitle>
        <CollapseContent>
        <p>{"Use the native summary to expand or collapse this section with a mouse or keyboard."}</p>
        </CollapseContent>
        </Collapse>
    }
}
