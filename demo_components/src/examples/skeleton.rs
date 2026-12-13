use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <div aria-label="Loading profile" aria-busy="true" class="space-y-4 w-64">
        <Skeleton class="h-16 w-16 rounded-full" />
        <Skeleton class="h-4 w-full" />
        <Skeleton class="h-4 w-4/5" />
        <Skeleton class="h-24 w-full" />
        </div>
    }
}
