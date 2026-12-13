use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    let open = use_state(|| false);
    let show = {
        let open = open.clone();
        Callback::from(move |_| open.set(true))
    };
    let onclose = {
        let open = open.clone();
        Callback::from(move |_| open.set(false))
    };
    html! {
        <>
        <Button text="Open dialog" color={ButtonBrandColors::Primary} onclick={show} />
        <Modal open={*open} {onclose} labelledby="confirm-title" describedby="confirm-description">
        <ModalBox>
        <h3 id="confirm-title" class="text-lg font-bold">{"Ready to publish?"}</h3>
        <p id="confirm-description" class="py-4">{"Escape, the backdrop, or the close action dismisses this native dialog."}</p>
        <ModalAction>
        <form method="dialog">
        <Button text="Close dialog" button_type={ButtonType::Submit} />
        </form>
        </ModalAction>
        </ModalBox>
        <ModalBackdrop />
        </Modal>
        </>
    }
}
