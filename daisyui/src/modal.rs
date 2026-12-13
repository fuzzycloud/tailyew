use gloo_events::EventListener;
use yew::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalPlacement {
    Top,
    Middle,
    Bottom,
    Start,
    End,
}
impl ModalPlacement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "modal-top",
            Self::Middle => "modal-middle",
            Self::Bottom => "modal-bottom",
            Self::Start => "modal-start",
            Self::End => "modal-end",
        }
    }
}
/// Controlled native dialog. Set open=false in onclose. Native showModal supplies
/// focus containment, Escape dismissal, and focus restoration.
#[derive(Clone, Properties, PartialEq)]
pub struct ModalProps {
    pub children: Html,
    #[prop_or_default]
    pub open: bool,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub labelledby: Option<AttrValue>,
    #[prop_or_default]
    pub describedby: Option<AttrValue>,
    #[prop_or_default]
    pub placement: Option<ModalPlacement>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onclose: Callback<()>,
    #[prop_or_default]
    pub onerror: Callback<String>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}
#[function_component(Modal)]
pub fn modal(props: &ModalProps) -> Html {
    let node_ref = props.node_ref.clone();
    use_effect_with(
        (node_ref.clone(), props.onclose.clone()),
        |(node_ref, onclose)| {
            let listener = node_ref.cast::<web_sys::HtmlDialogElement>().map(|dialog| {
                let onclose = onclose.clone();
                EventListener::new(&dialog, "close", move |_| onclose.emit(()))
            });
            move || drop(listener)
        },
    );
    let onerror = props.onerror.clone();
    use_effect_with((props.open, node_ref), move |(open, node_ref)| {
        if let Some(dialog) = node_ref.cast::<web_sys::HtmlDialogElement>() {
            if *open && !dialog.open() {
                if let Err(error) = dialog.show_modal() {
                    onerror.emit(format!("Unable to open dialog: {error:?}"));
                }
            } else if !*open && dialog.open() {
                dialog.close();
            }
        }
        || ()
    });
    html! { <dialog ref={props.node_ref.clone()} id={props.id.clone()} aria-label={props.aria_label.clone()}
    aria-labelledby={props.labelledby.clone()} aria-describedby={props.describedby.clone()}
    class={classes!("modal", props.placement.map(ModalPlacement::as_str), props.class.clone())}>{props.children.clone()}</dialog> }
}
#[derive(Clone, Properties, PartialEq)]
pub struct ModalBoxProps {
    pub children: Html,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub classes: Classes,
}
#[function_component(ModalBox)]
pub fn modal_box(props: &ModalBoxProps) -> Html {
    html! { <div class={classes!("modal-box", props.class.clone(), props.classes.clone())}>{props.children.clone()}</div> }
}
styled_component!(ModalAction, ModalActionProps, modal_action, div, "modal-action", ModalActionVariant { Default => "" });
#[derive(Clone, Properties, PartialEq)]
pub struct ModalBackdropProps {
    #[prop_or(AttrValue::from("Close dialog"))]
    pub label: AttrValue,
}
#[function_component(ModalBackdrop)]
pub fn modal_backdrop(props: &ModalBackdropProps) -> Html {
    html! { <form method="dialog" class="modal-backdrop"><button type="submit" aria-label={props.label.clone()}>{props.label.clone()}</button></form> }
}
