use crate::Size;
use yew::prelude::*;
#[derive(Clone, Properties, PartialEq)]
pub struct RatingProps {
    pub name: AttrValue,
    #[prop_or(0.0)]
    pub value: f64,
    #[prop_or(5)]
    pub max: u8,
    #[prop_or_default]
    pub half: bool,
    #[prop_or_default]
    pub readonly: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or(AttrValue::from("Rating"))]
    pub aria_label: AttrValue,
    #[prop_or_default]
    pub onchange: Callback<f64>,
}
#[function_component(Rating)]
pub fn rating(props: &RatingProps) -> Html {
    let max = props.max.clamp(1, 10);
    let factor = if props.half { 2 } else { 1 };
    let value = crate::progress::finite_progress(props.value, max as f64);
    let selected = (value * factor as f64).round() as u8;
    let class = classes!(
        "rating",
        props.size.map(Size::rating),
        props.half.then_some("rating-half"),
        props.class.clone()
    );
    if props.readonly {
        return html! { <div {class} role="img" aria-label={format!("{}: {} out of {}", props.aria_label, value, max)}>
            <div class="rating-hidden" aria-current={(selected == 0).to_string()} />
            {for (1..=max * factor).map(|i| html! { <div aria-current={(i == selected).to_string()}
                class={classes!("mask", "mask-star-2", "bg-warning", props.half.then_some(if i % 2 == 1 { "mask-half-1" } else { "mask-half-2" }))} /> })}
        </div> };
    }
    html! { <div {class} role="radiogroup" aria-label={props.aria_label.clone()}>
        {for (0..=max * factor).map(|i| {
            let on_change = props.onchange.clone();
            let score = i as f64 / factor as f64;
            html! { <input key={i} type="radio" name={props.name.clone()} value={score.to_string()} checked={i == selected} disabled={props.disabled}
                aria-label={if i == 0 { "Clear rating".to_string() } else { format!("{score} stars") }}
                onchange={Callback::from(move |_| on_change.emit(score))}
                class={classes!(if i == 0 { "rating-hidden" } else { "mask mask-star-2 bg-warning" }, (props.half && i > 0).then_some(if i % 2 == 1 { "mask-half-1" } else { "mask-half-2" }))} /> }
        })}
    </div> }
}
