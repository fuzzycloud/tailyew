use crate::Size;
use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStyle {
    Border,
    Dash,
}
impl CardStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Border => "card-border",
            Self::Dash => "card-dash",
        }
    }
}
/// Composable card container; compose with CardBody, CardTitle, and CardActions.
#[derive(Properties, PartialEq)]
pub struct CardProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub size: Option<Size>,
    #[prop_or_default]
    pub style: Option<CardStyle>,
    #[prop_or_default]
    pub side: bool,
    #[prop_or_default]
    pub image_full: bool,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
}
#[function_component(Card)]
pub fn card(props: &CardProps) -> Html {
    html! {
        <div aria-label={props.aria_label.clone()} class={classes!("card", props.size.map(Size::card), props.style.map(CardStyle::as_str), props.side.then_some("card-side"), props.image_full.then_some("image-full"), props.class.clone())}>
            {props.children.clone()}
        </div>
    }
}
#[derive(Properties, PartialEq)]
pub struct CardBodyProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(CardBody)]
pub fn card_body(props: &CardBodyProps) -> Html {
    html! { <div class={classes!("card-body", props.class.clone())}>{props.children.clone()}</div> }
}
#[derive(Properties, PartialEq)]
pub struct CardTitleProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(CardTitle)]
pub fn card_title(props: &CardTitleProps) -> Html {
    html! { <h3 class={classes!("card-title", props.class.clone())}>{props.children.clone()}</h3> }
}
#[derive(Properties, PartialEq)]
pub struct CardActionsProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(CardActions)]
pub fn card_actions(props: &CardActionsProps) -> Html {
    html! { <div class={classes!("card-actions", props.class.clone())}>{props.children.clone()}</div> }
}
