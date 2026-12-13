use yew::prelude::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollapseStyle {
    Arrow,
    Plus,
}
impl CollapseStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Arrow => "collapse-arrow",
            Self::Plus => "collapse-plus",
        }
    }
}
#[derive(Clone, Properties, PartialEq)]
pub struct CollapseProps {
    pub children: Html,
    /// Omit for native uncontrolled disclosure behavior.
    #[prop_or_default]
    pub open: Option<bool>,
    #[prop_or_default]
    pub style: Option<CollapseStyle>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub ontoggle: Callback<Event>,
}
#[function_component(Collapse)]
pub fn collapse(props: &CollapseProps) -> Html {
    html! { <details open={props.open.unwrap_or(false)} name={props.name.clone()} ontoggle={props.ontoggle.clone()}
    class={classes!("collapse", props.style.map(CollapseStyle::as_str), props.class.clone())}>{props.children.clone()}</details> }
}
styled_component!(CollapseTitle, CollapseTitleProps, collapse_title, summary, "collapse-title", CollapseTitleVariant { Default => "" });
styled_component!(CollapseContent, CollapseContentProps, collapse_content, div, "collapse-content", CollapseContentVariant { Default => "" });
