use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let page = use_state(|| 1usize);
    let onchange = {
        let page = page.clone();
        Callback::from(move |next| page.set(next))
    };
    html! {
        <div class="space-y-4">
        <Pagination class="flex-wrap" page={*page} total_pages={12usize} {onchange} />
        <p role="status">{format!("Showing page {} of 12", *page)}</p>
        </div>
    }
}
