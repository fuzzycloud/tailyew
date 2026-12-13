use yew::prelude::*;
#[derive(Clone, Properties, PartialEq)]
pub struct FabProps {
    pub children: Html,
    pub label: AttrValue,
    #[prop_or_default]
    pub flower: bool,
    #[prop_or_default]
    pub class: Classes,
}
#[function_component(Fab)]
pub fn fab(props: &FabProps) -> Html {
    html! { <div class={classes!("fab", props.flower.then_some("fab-flower"), props.class.clone())}>
        <button type="button" tabindex="0" aria-label={props.label.clone()} class="btn btn-lg btn-circle btn-primary">{"+"}</button>
        {props.children.clone()}
    </div> }
}
styled_component!(FabMainAction, FabMainActionProps, fab_main_action, div, "fab-main-action", FabMainActionVariant { Default => "" });
