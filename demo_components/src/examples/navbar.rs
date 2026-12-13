use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Navbar class="bg-base-200 rounded-box">
        <NavbarStart>
        <a class="btn btn-ghost" href="#/">{"TailYew"}</a>
        </NavbarStart>
        <NavbarCenter>
        <span class="text-sm">{"Workspace"}</span>
        </NavbarCenter>
        <NavbarEnd>
        <a class="btn btn-primary btn-sm" href="#/getting-started">{"Get started"}</a>
        </NavbarEnd>
        </Navbar>
    }
}
