use yew::prelude::*;
#[derive(Clone, Properties, PartialEq)]
pub struct DiffProps {
    pub before: Html,
    pub after: Html,
    pub label: AttrValue,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(Diff)]
pub fn diff(props: &DiffProps) -> Html {
    html! { <figure class={classes!("diff", props.class.clone())} tabindex="0" aria-label={props.label.clone()}>
        <div class="diff-item-1">{props.before.clone()}</div><div class="diff-item-2">{props.after.clone()}</div><div class="diff-resizer" />
    </figure> }
}
