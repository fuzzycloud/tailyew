//! Shared implementation for composable DaisyUI elements.
//! Concrete modules enumerate only the classes supported by DaisyUI 5.8.3.

/// Yew's HTML macro requires a boolean for checked; preserve_checked is the
/// public VTag API for genuinely uncontrolled checkbox and radio properties.
pub(crate) fn optional_checked(mut node: yew::Html, checked: Option<bool>) -> yew::Html {
    if checked.is_none() {
        if let yew::virtual_dom::VNode::VTag(tag) = &mut node {
            std::rc::Rc::make_mut(tag).preserve_checked();
        }
    }
    node
}

macro_rules! styled_component {
    ($name:ident, $props:ident, $render:ident, $tag:ident, $base:literal, $variant:ident { $($item:ident => $class:literal),* $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $variant { $($item),* }
        impl $variant {
            pub fn as_str(&self) -> &'static str { match self { $(Self::$item => $class),* } }
        }
        /// Composable native element. `variants` contains typed DaisyUI classes;
        /// `class` adds utility classes. Native attributes and events are forwarded.
        #[derive(Clone, yew::Properties, PartialEq)]
        pub struct $props {
            #[prop_or_default] pub children: yew::Html,
            #[prop_or_default] pub variants: Vec<$variant>,
            #[prop_or_default] pub class: yew::Classes,
            #[prop_or_default] pub id: Option<yew::AttrValue>,
            #[prop_or_default] pub aria_label: Option<yew::AttrValue>,
            #[prop_or_default] pub labelledby: Option<yew::AttrValue>,
            #[prop_or_default] pub describedby: Option<yew::AttrValue>,
            #[prop_or_default] pub role: Option<yew::AttrValue>,
            #[prop_or_default] pub style: Option<yew::AttrValue>,
            #[prop_or_default] pub title: Option<yew::AttrValue>,
            #[prop_or_default] pub tabindex: Option<i32>,
            #[prop_or_default] pub html_for: Option<yew::AttrValue>,
            #[prop_or_default] pub node_ref: yew::NodeRef,
            #[prop_or_default] pub onclick: yew::Callback<yew::MouseEvent>,
        }
        #[yew::function_component($name)]
        pub fn $render(props: &$props) -> yew::Html {
            yew::html! {
                <$tag ref={props.node_ref.clone()} id={props.id.clone()}
                    class={yew::classes!($base.split_whitespace().collect::<yew::Classes>(), props.variants.iter().map($variant::as_str).collect::<yew::Classes>(), props.class.clone())}
                    aria-label={props.aria_label.clone()} aria-labelledby={props.labelledby.clone()}
                    aria-describedby={props.describedby.clone()} role={props.role.clone()}
                    style={props.style.clone()} title={props.title.clone()}
                    tabindex={props.tabindex.map(|v| v.to_string())} for={props.html_for.clone()}
                    onclick={props.onclick.clone()}>
                    {props.children.clone()}
                </$tag>
            }
        }
    };
}
