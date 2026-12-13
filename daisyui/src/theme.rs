//! Shared, typed visual options. Class names stay literal so Tailwind can discover them.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Neutral,
    Primary,
    Secondary,
    Accent,
    Info,
    Success,
    Warning,
    Error,
}

impl Color {
    pub fn button(self) -> &'static str {
        match self {
            Self::Neutral => "btn-neutral",
            Self::Primary => "btn-primary",
            Self::Secondary => "btn-secondary",
            Self::Accent => "btn-accent",
            Self::Info => "btn-info",
            Self::Success => "btn-success",
            Self::Warning => "btn-warning",
            Self::Error => "btn-error",
        }
    }
    pub fn badge(self) -> &'static str {
        match self {
            Self::Neutral => "badge-neutral",
            Self::Primary => "badge-primary",
            Self::Secondary => "badge-secondary",
            Self::Accent => "badge-accent",
            Self::Info => "badge-info",
            Self::Success => "badge-success",
            Self::Warning => "badge-warning",
            Self::Error => "badge-error",
        }
    }
    pub fn input(self) -> &'static str {
        match self {
            Self::Neutral => "input-neutral",
            Self::Primary => "input-primary",
            Self::Secondary => "input-secondary",
            Self::Accent => "input-accent",
            Self::Info => "input-info",
            Self::Success => "input-success",
            Self::Warning => "input-warning",
            Self::Error => "input-error",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl Size {
    pub fn button(self) -> &'static str {
        match self {
            Self::ExtraSmall => "btn-xs",
            Self::Small => "btn-sm",
            Self::Medium => "btn-md",
            Self::Large => "btn-lg",
            Self::ExtraLarge => "btn-xl",
        }
    }
    pub fn badge(self) -> &'static str {
        match self {
            Self::ExtraSmall => "badge-xs",
            Self::Small => "badge-sm",
            Self::Medium => "badge-md",
            Self::Large => "badge-lg",
            Self::ExtraLarge => "badge-xl",
        }
    }
    pub fn input(self) -> &'static str {
        match self {
            Self::ExtraSmall => "input-xs",
            Self::Small => "input-sm",
            Self::Medium => "input-md",
            Self::Large => "input-lg",
            Self::ExtraLarge => "input-xl",
        }
    }
    pub fn card(self) -> &'static str {
        match self {
            Self::ExtraSmall => "card-xs",
            Self::Small => "card-sm",
            Self::Medium => "card-md",
            Self::Large => "card-lg",
            Self::ExtraLarge => "card-xl",
        }
    }
}
