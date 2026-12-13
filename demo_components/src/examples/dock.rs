use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let active = use_state(|| 0usize);
    html! {
        <Dock class="static rounded-box border border-base-300" aria_label="Workspace navigation">{for ["Home", "Inbox", "Settings"].iter().enumerate().map(|(i, label)| {let active = active.clone(); let selected = *active == i; html!{<button type="button" class={classes!(selected.then_some("dock-active"))} aria-current={selected.then_some("page")} onclick={Callback::from(move |_| active.set(i))}>
        <span aria-hidden="true">{["⌂","✉","⚙"][i]}</span>
        <DockLabel>{*label}</DockLabel>
        </button>}})}</Dock>
    }
}
