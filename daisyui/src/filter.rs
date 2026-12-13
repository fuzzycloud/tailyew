use yew::prelude::*;
#[derive(Clone, Properties, PartialEq)]
pub struct FilterProps {
    pub name: AttrValue,
    pub options: Vec<AttrValue>,
    #[prop_or_default]
    pub value: Option<usize>,
    #[prop_or_default]
    pub onchange: Callback<Option<usize>>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or(AttrValue::from("Filter options"))]
    pub aria_label: AttrValue,
}
#[function_component(Filter)]
pub fn filter(props: &FilterProps) -> Html {
    let reset = props.onchange.reform(|_| None);
    html! { <div class={classes!("filter", props.class.clone())} role="radiogroup" aria-label={props.aria_label.clone()}>
        <input class="btn filter-reset" type="radio" name={props.name.clone()} aria-label="Clear filter" checked={props.value.is_none()} onchange={reset} />
        {for props.options.iter().enumerate().map(|(i, label)| html!{
            <input key={i} class="btn" type="radio" name={props.name.clone()} aria-label={label.clone()} value={i.to_string()}
                checked={props.value == Some(i)} onchange={props.onchange.reform(move |_| Some(i))} />
        })}
    </div> }
}
