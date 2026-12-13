use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <div class="space-y-4">
        <p class="flex gap-3 items-center">
        <Status color={Color::Success} label="Online" />{"All systems operational"}</p>
        <p class="flex gap-3 items-center">
        <Status color={Color::Warning} label="Degraded" />{"Background jobs delayed"}</p>
        <p class="flex gap-3 items-center">
        <Status color={Color::Error} label="Offline" />{"Worker unavailable"}</p>
        </div>
    }
}
