use yew::prelude::*;
/// DaisyUI's Cally adapter. Load the cally module once in your application.
/// The demo bundles cally locally; onchange is the native custom-element change event.
#[derive(Clone, Properties, PartialEq)]
pub struct CalendarProps {
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub min: Option<AttrValue>,
    #[prop_or_default]
    pub max: Option<AttrValue>,
    #[prop_or(AttrValue::from("en-GB"))]
    pub locale: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onchange: Callback<Event>,
    #[prop_or_default]
    pub onvalue: Callback<String>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(Calendar)]
pub fn calendar(props: &CalendarProps) -> Html {
    use_effect_with(
        (
            props.node_ref.clone(),
            props.onchange.clone(),
            props.onvalue.clone(),
        ),
        |(node_ref, onchange, onvalue)| {
            let listener = node_ref.cast::<web_sys::HtmlElement>().map(|element| {
                let onchange = onchange.clone();
                let onvalue = onvalue.clone();
                let target = element.clone();
                gloo_events::EventListener::new(&element, "change", move |event| {
                    if let Ok(value) = js_sys::Reflect::get(&target, &"value".into()) {
                        if let Some(value) = value.as_string() {
                            onvalue.emit(value);
                        }
                    }
                    onchange.emit(event.clone());
                })
            });
            move || drop(listener)
        },
    );
    html! { <calendar-date ref={props.node_ref.clone()} class={classes!("cally", props.class.clone())}
        value={props.value.clone()} min={props.min.clone()} max={props.max.clone()} locale={props.locale.clone()}>
        <button type="button" slot="previous" aria-label="Previous month">{"‹"}</button>
        <button type="button" slot="next" aria-label="Next month">{"›"}</button>
        <calendar-month />
    </calendar-date> }
}
