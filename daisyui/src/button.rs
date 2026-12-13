use yew::prelude::*;

#[derive(PartialEq, Clone)]
pub enum ButtonBrandColors {
    Primary,
    Secondary,
    Accent,
    Ghost,
    Link,
    Neutral,
    Info,
    Success,
    Warning,
    Error,
}

#[derive(PartialEq, Clone)]
pub enum ButtonOutline {
    OutlinePrimary,
    OutlineSecondary,
    OutlineAccent,
    Outline,
}

#[derive(PartialEq, Clone)]
pub enum ButtonOutlineColor {
    OutlineColorInfo,
    OutlineColorSuccess,
    OutlineColorWarning,
    OutlineColorError,
}

#[derive(PartialEq, Clone)]
pub enum ButtonSize {
    Large,
    Small,
    ExtraSmall,
    Medium,
    ExtraLarge,
}

#[derive(PartialEq, Clone)]
pub enum ButtonTag {
    Link,
    Button,
    Input,
    Submit,
    Reset,
}

#[derive(PartialEq, Clone)]
pub enum ButtonType {
    Submit,
    Reset,
    Button,
}

impl ButtonBrandColors {
    pub fn as_str(&self) -> &'static str {
        match self {
            ButtonBrandColors::Neutral => "btn-neutral",
            ButtonBrandColors::Info => "btn-info",
            ButtonBrandColors::Success => "btn-success",
            ButtonBrandColors::Warning => "btn-warning",
            ButtonBrandColors::Error => "btn-error",
            ButtonBrandColors::Primary => "btn-primary",
            ButtonBrandColors::Secondary => "btn-secondary",
            ButtonBrandColors::Accent => "btn-accent",
            ButtonBrandColors::Ghost => "btn-ghost",
            ButtonBrandColors::Link => "btn-link",
        }
    }
}

impl ButtonOutlineColor {
    pub fn as_str(&self) -> &'static str {
        match self {
            ButtonOutlineColor::OutlineColorInfo => "btn-outline btn-info",
            ButtonOutlineColor::OutlineColorSuccess => "btn-outline btn-success",
            ButtonOutlineColor::OutlineColorWarning => "btn-outline btn-warning",
            ButtonOutlineColor::OutlineColorError => "btn-outline btn-error",
        }
    }
}

impl ButtonOutline {
    pub fn as_str(&self) -> &'static str {
        match self {
            ButtonOutline::Outline => "btn-outline",
            ButtonOutline::OutlinePrimary => "btn-outline btn-primary",
            ButtonOutline::OutlineSecondary => "btn-outline btn-secondary",
            ButtonOutline::OutlineAccent => "btn-outline btn-accent",
        }
    }
}

impl ButtonSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            ButtonSize::Medium => "btn-md",
            ButtonSize::ExtraLarge => "btn-xl",
            ButtonSize::Large => "btn-lg",
            ButtonSize::Small => "btn-sm",
            ButtonSize::ExtraSmall => "btn-xs",
        }
    }
}

/// Visual treatment, independent of the button color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonStyle {
    Outline,
    Dash,
    Soft,
    Ghost,
    Link,
}
impl ButtonStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Outline => "btn-outline",
            Self::Dash => "btn-dash",
            Self::Soft => "btn-soft",
            Self::Ghost => "btn-ghost",
            Self::Link => "btn-link",
        }
    }
}
impl ButtonType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Submit => "submit",
            Self::Reset => "reset",
            Self::Button => "button",
        }
    }
}

/// Native button props. Defaults to type="button" to avoid accidental form submission.
/// Children, when present, replace `text`. Legacy outline props remain supported.
#[derive(Properties, PartialEq)]
pub struct ButtonProps {
    #[prop_or_default]
    pub text: AttrValue,
    #[prop_or_default]
    pub children: Html,
    #[prop_or_default]
    pub color: Option<ButtonBrandColors>,
    #[prop_or_default]
    pub style: Option<ButtonStyle>,
    #[prop_or_default]
    pub outline: Option<ButtonOutline>,
    #[prop_or_default]
    pub outlinecolor: Option<ButtonOutlineColor>,
    #[prop_or_default]
    pub is_outline: bool,
    #[prop_or_default]
    pub size: Option<ButtonSize>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or(ButtonType::Button)]
    pub button_type: ButtonType,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub loading: bool,
    #[prop_or_default]
    pub block: bool,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub name: Option<AttrValue>,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
    #[prop_or_default]
    pub node_ref: NodeRef,
}

#[function_component(Button)]
pub fn button(props: &ButtonProps) -> Html {
    html! {
        <button ref={props.node_ref.clone()} id={props.id.clone()}
            name={props.name.clone()} value={props.value.clone()}
            type={props.button_type.as_str()} disabled={props.disabled || props.loading}
            aria-label={props.aria_label.clone()} aria-busy={props.loading.to_string()}
            onclick={props.onclick.clone()}
            class={classes!("btn",
                props.color.as_ref().map(|x| x.as_str()),
                props.size.as_ref().map(|x| x.as_str()),
                props.style.map(ButtonStyle::as_str),
                props.outline.as_ref().map(|x| x.as_str()),
                props.outlinecolor.as_ref().map(|x| x.as_str()),
                props.is_outline.then_some("btn-outline"),
                props.block.then_some("btn-block"), props.class.clone())}>
            {if props.loading { html!{<span class="loading loading-spinner loading-xs" aria-hidden="true" />} } else { Html::default() }}
            {if props.children == Html::default() { html!{ {props.text.clone()} } } else { html!{ {props.children.clone()} } }}
        </button>
    }
}
