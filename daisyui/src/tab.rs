use yew::prelude::*;

styled_component!(Tabs, TabsProps, tabs, div, "tabs", TabsVariant {
    Box => "tabs-box", Border => "tabs-border", Lift => "tabs-lift", Top => "tabs-top", Bottom => "tabs-bottom",
    ExtraSmall => "tabs-xs", Small => "tabs-sm", Medium => "tabs-md", Large => "tabs-lg", ExtraLarge => "tabs-xl"
});
#[derive(Clone, Properties, PartialEq)]
pub struct TabProps {
    pub children: Html,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub controls: Option<AttrValue>,
    #[prop_or_default]
    pub selected: bool,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub onkeydown: Callback<KeyboardEvent>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(Tab)]
pub fn tab(props: &TabProps) -> Html {
    html! { <button ref={props.node_ref.clone()} type="button" role="tab" id={props.id.clone()} aria-controls={props.controls.clone()}
    aria-selected={props.selected.to_string()} tabindex={if props.selected {"0"} else {"-1"}} disabled={props.disabled}
    onclick={props.onclick.clone()} onkeydown={props.onkeydown.clone()}
    class={classes!("tab", props.selected.then_some("tab-active"), props.disabled.then_some("tab-disabled"), props.class.clone())}>{props.children.clone()}</button> }
}
#[derive(Clone, PartialEq)]
pub struct TabItem {
    pub label: AttrValue,
    pub content: Html,
    pub disabled: bool,
}
impl TabItem {
    pub fn new(label: impl Into<AttrValue>, content: Html) -> Self {
        Self {
            label: label.into(),
            content,
            disabled: false,
        }
    }
}
#[derive(Clone, Properties, PartialEq)]
pub struct TabSetProps {
    pub id: AttrValue,
    pub items: Vec<TabItem>,
    #[prop_or_default]
    pub selected: Option<usize>,
    #[prop_or_default]
    pub onchange: Callback<usize>,
    #[prop_or_default]
    pub variants: Vec<TabsVariant>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or(AttrValue::from("Content tabs"))]
    pub aria_label: AttrValue,
}
/// Managed tabs implement roving focus, arrows, Home/End, and labelled panels.
#[function_component(TabSet)]
pub fn tab_set(props: &TabSetProps) -> Html {
    let state = use_state(|| 0usize);
    let enabled: Vec<_> = props
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| !item.disabled)
        .map(|(i, _)| i)
        .collect();
    let requested = props.selected.unwrap_or(*state);
    let selected = if enabled.contains(&requested) {
        requested
    } else {
        enabled.first().copied().unwrap_or(0)
    };
    let refs: Vec<NodeRef> = props.items.iter().map(|_| NodeRef::default()).collect();
    let change = {
        let state = state.clone();
        let callback = props.onchange.clone();
        let controlled = props.selected.is_some();
        Callback::from(move |i| {
            if !controlled {
                state.set(i);
            }
            callback.emit(i);
        })
    };
    html! { <div class={props.class.clone()}>
        <div role="tablist" aria-label={props.aria_label.clone()} class={classes!("tabs", props.variants.iter().map(TabsVariant::as_str).collect::<Classes>())}>
            {for props.items.iter().enumerate().map(|(i, item)| {
                let onclick = change.reform(move |_| i);
                let onkeydown = { let enabled = enabled.clone(); let change = change.clone(); let refs = refs.clone(); Callback::from(move |event: KeyboardEvent| {
                    if enabled.is_empty() { return; }
                    let position = enabled.iter().position(|n| *n == i).unwrap_or(0);
                    let target = match event.key().as_str() {
                        "ArrowRight" => Some(enabled[(position + 1) % enabled.len()]),
                        "ArrowLeft" => Some(enabled[(position + enabled.len() - 1) % enabled.len()]),
                        "Home" => enabled.first().copied(), "End" => enabled.last().copied(), _ => None,
                    };
                    if let Some(target) = target { event.prevent_default(); change.emit(target); if let Some(element) = refs[target].cast::<web_sys::HtmlElement>() { let _ = element.focus(); } }
                }) };
                html! { <Tab key={i} id={format!("{}-tab-{i}", props.id)} controls={format!("{}-panel-{i}", props.id)}
                    selected={selected == i} disabled={item.disabled} node_ref={refs[i].clone()} {onclick} {onkeydown}>{item.label.clone()}</Tab> }
            })}
        </div>
        {for props.items.iter().enumerate().map(|(i, item)| html! { <div key={i} role="tabpanel" id={format!("{}-panel-{i}", props.id)}
            aria-labelledby={format!("{}-tab-{i}", props.id)} hidden={selected != i} tabindex="0" class="p-5 border border-base-300 rounded-box">{item.content.clone()}</div> })}
    </div> }
}
