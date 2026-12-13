use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <List class="bg-base-100 rounded-box border border-base-300 w-full">
        <ListRow>
        <div class="font-semibold">{"Cargo.toml"}</div>
        <div>{"Workspace dependencies"}</div>
        <Badge style={BadgeStyle::Soft} color={Color::Success}>{"Updated"}</Badge>
        </ListRow>
        <ListRow>
        <div class="font-semibold">{"README.md"}</div>
        <div>{"Project documentation"}</div>
        <Badge style={BadgeStyle::Soft}>{"Reviewed"}</Badge>
        </ListRow>
        </List>
    }
}
