//! Public API tests assert rendered native behavior, not implementation details.
use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(DefaultButton)]
fn default_button() -> Html {
    html! { <form><Button text="Safe action" /></form> }
}
#[tokio::test]
async fn button_does_not_submit_forms_by_default() {
    let html = yew::ServerRenderer::<DefaultButton>::new()
        .hydratable(false)
        .render()
        .await;
    assert!(html.contains("type=\"button\""));
    assert!(html.contains("Safe action"));
    assert!(!html.contains("disabled"));
}
#[function_component(LoadingButton)]
fn loading_button() -> Html {
    html! { <Button text="Fallback" loading=true color={ButtonBrandColors::Primary} style={ButtonStyle::Outline} size={ButtonSize::Large} class="custom" aria_label="Save document"><span>{"Save"}</span></Button> }
}
#[tokio::test]
async fn loading_button_is_disabled_and_exposes_accessible_state() {
    let html = yew::ServerRenderer::<LoadingButton>::new()
        .hydratable(false)
        .render()
        .await;
    for expected in [
        "disabled",
        "aria-busy=\"true\"",
        "aria-label=\"Save document\"",
        "aria-hidden=\"true\"",
        "btn-primary",
        "btn-outline",
        "btn-lg",
        "custom",
        "<span>Save</span>",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("Fallback"));
}
#[function_component(InlineBadge)]
fn inline_badge() -> Html {
    html! { <Badge color={Color::Success} style={BadgeStyle::Soft} size={Size::Small}>{"Published"}</Badge> }
}
#[tokio::test]
async fn badge_is_inline_and_keeps_status_text() {
    let html = yew::ServerRenderer::<InlineBadge>::new()
        .hydratable(false)
        .render()
        .await;
    assert!(html.starts_with("<span"));
    for expected in ["badge-success", "badge-soft", "badge-sm", "Published"] {
        assert!(html.contains(expected));
    }
}
#[function_component(Alerts)]
fn alerts() -> Html {
    html! { <><Alert color={AlertColor::Success}><span>{"Saved"}</span></Alert><Alert color={AlertColor::Error} urgent=true dismissible=true close_label="Close error"><span>{"Try again"}</span></Alert></> }
}
#[tokio::test]
async fn alerts_distinguish_routine_and_urgent_messages() {
    let html = yew::ServerRenderer::<Alerts>::new()
        .hydratable(false)
        .render()
        .await;
    for expected in [
        "role=\"status\"",
        "role=\"alert\"",
        "aria-label=\"Close error\"",
        "type=\"button\"",
        "alert-success",
        "alert-error",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
#[function_component(ComposedCard)]
fn composed_card() -> Html {
    html! { <Card style={CardStyle::Border} size={Size::Small}><CardBody><CardTitle>{"Project"}</CardTitle><p>{"Description"}</p><CardActions class="justify-end"><Button text="Open" /></CardActions></CardBody></Card> }
}
#[tokio::test]
async fn card_composes_without_required_class_props() {
    let html = yew::ServerRenderer::<ComposedCard>::new()
        .hydratable(false)
        .render()
        .await;
    for expected in [
        "card-border",
        "card-sm",
        "<h3 class=\"card-title\">Project</h3>",
        "card-actions justify-end",
        "Description",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
#[function_component(ValidatedInput)]
fn validated_input() -> Html {
    html! { <TextInput id="email" name="email" input_type={TextInputTypes::Email} value={String::from("ada@example.com")} required=true readonly=true invalid=true describedby="email-error" autocomplete="email" color={Color::Error} size={Size::Large} minlength={3usize} maxlength={100usize} /> }
}
#[tokio::test]
async fn input_forwards_value_validation_and_accessibility() {
    let html = yew::ServerRenderer::<ValidatedInput>::new()
        .hydratable(false)
        .render()
        .await;
    for expected in [
        "id=\"email\"",
        "name=\"email\"",
        "type=\"email\"",
        "value=\"ada@example.com\"",
        "required",
        "readonly",
        "aria-invalid=\"true\"",
        "aria-describedby=\"email-error\"",
        "input-error",
        "input-lg",
        "minlength=\"3\"",
        "maxlength=\"100\"",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
}
