use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Dropdown>
        <DropdownTrigger>{"Open actions"}</DropdownTrigger>
        <DropdownContent class="menu bg-base-100 rounded-box z-10 w-52 p-2 shadow-sm">
        <li>
        <a href="#/components">{"Browse components"}</a>
        </li>
        <li>
        <a href="#/getting-started">{"Installation guide"}</a>
        </li>
        </DropdownContent>
        </Dropdown>
    }
}
