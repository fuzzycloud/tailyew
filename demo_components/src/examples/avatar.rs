use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <AvatarGroup>
        <Avatar variants={vec![AvatarVariant::Online, AvatarVariant::Placeholder]}>
        <div class="bg-primary text-primary-content w-16 rounded-full">
        <span>{"KD"}</span>
        </div>
        </Avatar>
        <Avatar variants={vec![AvatarVariant::Offline, AvatarVariant::Placeholder]}>
        <div class="bg-secondary text-secondary-content w-16 rounded-full">
        <span>{"FC"}</span>
        </div>
        </Avatar>
        </AvatarGroup>
    }
}
