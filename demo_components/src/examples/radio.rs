use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let selected = use_state(|| String::from("rust"));
    html! {
        <div class="space-y-4">{for [("rust","Rust"),("web","WebAssembly")].into_iter().map(|(value,label)| {let selected = selected.clone(); let checked = *selected == value; html!{<label class="flex gap-3 items-center">
        <Radio name="platform" value={value} {checked} color={Color::Primary} onchange={Callback::from(move |_| selected.set(value.into()))} />{label}</label>}})}<p role="status">{format!("Selected: {}", *selected)}</p>
        </div>
    }
}
