use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <>
        <Megamenu aria_label="Product navigation">
        <MegamenuTrigger target="product-menu">{"Products"}</MegamenuTrigger>
        <a href="#/getting-started">{"Documentation"}</a>
        <MegamenuIndicator />
        </Megamenu>
        <MegamenuContent id="product-menu">
        <Menu>
        <li>
        <a href="#/components">{"Component catalog"}</a>
        </li>
        <li>
        <a href="https://fuzzycloud.in/">{"Fuzzy Cloud projects"}</a>
        </li>
        </Menu>
        </MegamenuContent>
        </>
    }
}
