use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Tooltip text="Saves your current project" placement={TooltipPlacement::Top}>
        <Button text="Save project" aria_label="Save project (saves your current project)" />
        </Tooltip>
    }
}
