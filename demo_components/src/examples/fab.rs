use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let result = use_state(|| String::from("Choose an action"));
    let create = {
        let result = result.clone();
        Callback::from(move |_| result.set("New draft created".into()))
    };
    let save = {
        let result = result.clone();
        Callback::from(move |_| result.set("Workspace saved".into()))
    };
    html! {
        <div class="w-full min-h-64 relative">
        <Fab label="Workspace actions" class="absolute">
        <Button text="Create draft" onclick={create} />
        <Button text="Save workspace" onclick={save} />
        </Fab>
        <p role="status">{(*result).clone()}</p>
        </div>
    }
}
