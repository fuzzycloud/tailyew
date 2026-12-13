use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let saved = use_state(|| false);
    let onclick = {
        let saved = saved.clone();
        Callback::from(move |_| saved.set(!*saved))
    };
    html! {
        <Card style={CardStyle::Border} class="max-w-sm bg-base-100">
        <CardBody>
        <Badge color={Color::Success} style={BadgeStyle::Soft}>{"New"}</Badge>
        <CardTitle>{"Your next project"}</CardTitle>
        <p>{"Build it in Rust. Give it a little character."}</p>
        <CardActions class="justify-end">
        <Button color={ButtonBrandColors::Primary} {onclick}>{if *saved {"Saved"} else {"Save project"}}</Button>
        </CardActions>
        <p role="status">{if *saved {"Project saved to your collection."} else {"Ready when you are."}}</p>
        </CardBody>
        </Card>
    }
}
