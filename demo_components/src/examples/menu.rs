use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Menu class="bg-base-200 rounded-box w-64" variants={vec![MenuVariant::Small]}>
        <MenuTitle>{"Workspace"}</MenuTitle>
        <MenuItem>
        <a href="#/components">{"Components"}</a>
        </MenuItem>
        <MenuItem>
        <details>
        <summary>{"Resources"}</summary>
        <ul>
        <li>
        <a href="#/getting-started">{"Installation"}</a>
        </li>
        <li>
        <a href="colophon/">{"Colophon"}</a>
        </li>
        </ul>
        </details>
        </MenuItem>
        </Menu>
    }
}
