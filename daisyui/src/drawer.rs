use yew::prelude::*;

#[derive(Clone, PartialEq)]
struct DrawerContext {
    id: AttrValue,
    open: bool,
    change: Callback<bool>,
    trigger: NodeRef,
}
#[derive(Clone, Properties, PartialEq)]
pub struct DrawerProps {
    pub id: AttrValue,
    pub children: Html,
    #[prop_or_default]
    pub open: Option<bool>,
    #[prop_or_default]
    pub end: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onchange: Callback<bool>,
}
/// A nonmodal sidebar. Controlled when open is provided; otherwise owns its state.
#[function_component(Drawer)]
pub fn drawer(props: &DrawerProps) -> Html {
    let internal = use_state(|| false);
    let trigger = use_node_ref();
    let open = props.open.unwrap_or(*internal);
    let change = {
        let internal = internal.clone();
        let controlled = props.open.is_some();
        let callback = props.onchange.clone();
        let trigger = trigger.clone();
        Callback::from(move |next: bool| {
            if !controlled {
                internal.set(next);
            }
            callback.emit(next);
            if !next {
                if let Some(element) = trigger.cast::<web_sys::HtmlElement>() {
                    let _ = element.focus();
                }
            }
        })
    };
    let onchange = {
        let change = change.clone();
        Callback::from(move |event: Event| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                change.emit(input.checked());
            }
        })
    };
    let onkeydown = {
        let change = change.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" && open {
                event.prevent_default();
                change.emit(false);
            }
        })
    };
    let context = DrawerContext {
        id: props.id.clone(),
        open,
        change,
        trigger,
    };
    html! { <ContextProvider<DrawerContext> context={context}>
        <div class={classes!("drawer", props.end.then_some("drawer-end"), props.class.clone())} {onkeydown}>
            <input id={props.id.clone()} type="checkbox" class="drawer-toggle" checked={open} {onchange} tabindex="-1" aria-hidden="true" />
            {props.children.clone()}
        </div>
    </ContextProvider<DrawerContext>> }
}
styled_component!(DrawerContent, DrawerContentProps, drawer_content, div, "drawer-content", DrawerContentVariant { Default => "" });
#[derive(Clone, Properties, PartialEq)]
pub struct DrawerSideProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(DrawerSide)]
pub fn drawer_side(props: &DrawerSideProps) -> Html {
    let context = use_context::<DrawerContext>().expect("DrawerSide requires Drawer");
    html! { <div id={format!("{}-panel", context.id)} class={classes!("drawer-side", props.class.clone())}
        aria-hidden={(!context.open).to_string()} inert={!context.open}>
        <label for={context.id.clone()} class="drawer-overlay" aria-hidden="true" />
        {props.children.clone()}
    </div> }
}
#[derive(Clone, Properties, PartialEq)]
pub struct DrawerTriggerProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(DrawerTrigger)]
pub fn drawer_trigger(props: &DrawerTriggerProps) -> Html {
    let context = use_context::<DrawerContext>().expect("DrawerTrigger requires Drawer");
    let open = context.open;
    let change = context.change;
    html! { <button ref={context.trigger} type="button" class={classes!("btn", "drawer-button", props.class.clone())}
    aria-expanded={open.to_string()} aria-controls={format!("{}-panel", context.id)}
    onclick={Callback::from(move |_| change.emit(!open))}>{props.children.clone()}</button> }
}
#[function_component(DrawerClose)]
pub fn drawer_close() -> Html {
    let context = use_context::<DrawerContext>().expect("DrawerClose requires Drawer");
    html! { <button type="button" class="btn btn-sm" onclick={context.change.reform(|_| false)}>{"Close sidebar"}</button> }
}
