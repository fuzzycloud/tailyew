use yew::prelude::*;
#[derive(Clone, Properties, PartialEq)]
pub struct AccordionProps {
    pub children: Html,
    pub name: AttrValue,
    pub title: AttrValue,
    #[prop_or_default]
    pub checked: Option<bool>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or(crate::collapse::CollapseStyle::Arrow)]
    pub style: crate::collapse::CollapseStyle,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onchange: Callback<Event>,
}
#[function_component(Accordion)]
pub fn accordion(props: &AccordionProps) -> Html {
    html! { <div class={classes!("collapse", props.style.as_str(), props.class.clone())}>
        {crate::component::optional_checked(html! { <input type="radio" id={props.id.clone()} name={props.name.clone()} checked={props.checked.unwrap_or(false)} aria-label={props.title.clone()} onchange={props.onchange.clone()} /> }, props.checked)}
        <div class="collapse-title font-semibold">{props.title.clone()}</div><div class="collapse-content">{props.children.clone()}</div>
    </div> }
}
