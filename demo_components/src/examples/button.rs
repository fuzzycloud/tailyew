use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let count = use_state(|| 0u32);
    let onclick = {
        let count = count.clone();
        Callback::from(move |_| count.set(*count + 1))
    };
    html! {
        <>
        <Button color={ButtonBrandColors::Primary} {onclick}>{format!("Clicked {} times", *count)}</Button>
        <Button text="Saving" loading=true color={ButtonBrandColors::Primary} />
        <Button text="Disabled" disabled=true />
        <Button text="Outline" color={ButtonBrandColors::Primary} style={ButtonStyle::Outline} />
        <Button text="Soft" color={ButtonBrandColors::Success} style={ButtonStyle::Soft} />
        <Button text="Small" size={ButtonSize::Small} />
        <Button text="Large" size={ButtonSize::Large} />
        <p role="status" class="w-full">{format!("Action count: {}", *count)}</p>
        </>
    }
}
