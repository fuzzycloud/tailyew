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
    pub fn checkbox(self) -> &'static str {
        match self {
            Self::Neutral => "checkbox-neutral",
            Self::Primary => "checkbox-primary",
            Self::Secondary => "checkbox-secondary",
            Self::Accent => "checkbox-accent",
            Self::Info => "checkbox-info",
            Self::Success => "checkbox-success",
            Self::Warning => "checkbox-warning",
            Self::Error => "checkbox-error",
        }
    }

    pub fn radio(self) -> &'static str {
        match self {
            Self::Neutral => "radio-neutral",
            Self::Primary => "radio-primary",
            Self::Secondary => "radio-secondary",
            Self::Accent => "radio-accent",
            Self::Info => "radio-info",
            Self::Success => "radio-success",
            Self::Warning => "radio-warning",
            Self::Error => "radio-error",
        }
    }

    pub fn toggle(self) -> &'static str {
        match self {
            Self::Neutral => "toggle-neutral",
            Self::Primary => "toggle-primary",
            Self::Secondary => "toggle-secondary",
            Self::Accent => "toggle-accent",
            Self::Info => "toggle-info",
            Self::Success => "toggle-success",
            Self::Warning => "toggle-warning",
            Self::Error => "toggle-error",
        }
    }

    pub fn range(self) -> &'static str {
        match self {
            Self::Neutral => "range-neutral",
            Self::Primary => "range-primary",
            Self::Secondary => "range-secondary",
            Self::Accent => "range-accent",
            Self::Info => "range-info",
            Self::Success => "range-success",
            Self::Warning => "range-warning",
            Self::Error => "range-error",
        }
    }

    pub fn select(self) -> &'static str {
        match self {
            Self::Neutral => "select-neutral",
            Self::Primary => "select-primary",
            Self::Secondary => "select-secondary",
            Self::Accent => "select-accent",
            Self::Info => "select-info",
            Self::Success => "select-success",
            Self::Warning => "select-warning",
            Self::Error => "select-error",
        }
    }

    pub fn textarea(self) -> &'static str {
        match self {
            Self::Neutral => "textarea-neutral",
            Self::Primary => "textarea-primary",
            Self::Secondary => "textarea-secondary",
            Self::Accent => "textarea-accent",
            Self::Info => "textarea-info",
            Self::Success => "textarea-success",
            Self::Warning => "textarea-warning",
            Self::Error => "textarea-error",
        }
    }

    pub fn file_input(self) -> &'static str {
        match self {
            Self::Neutral => "file-input-neutral",
            Self::Primary => "file-input-primary",
            Self::Secondary => "file-input-secondary",
            Self::Accent => "file-input-accent",
            Self::Info => "file-input-info",
            Self::Success => "file-input-success",
            Self::Warning => "file-input-warning",
            Self::Error => "file-input-error",
        }
    }

    pub fn otp(self) -> &'static str {
        match self {
            Self::Neutral => "otp-neutral",
            Self::Primary => "otp-primary",
            Self::Secondary => "otp-secondary",
            Self::Accent => "otp-accent",
            Self::Info => "otp-info",
            Self::Success => "otp-success",
            Self::Warning => "otp-warning",
            Self::Error => "otp-error",
        }
    }

    pub fn progress(self) -> &'static str {
        match self {
            Self::Neutral => "progress-neutral",
            Self::Primary => "progress-primary",
            Self::Secondary => "progress-secondary",
            Self::Accent => "progress-accent",
            Self::Info => "progress-info",
            Self::Success => "progress-success",
            Self::Warning => "progress-warning",
            Self::Error => "progress-error",
        }
    }

    pub fn status(self) -> &'static str {
        match self {
            Self::Neutral => "status-neutral",
            Self::Primary => "status-primary",
            Self::Secondary => "status-secondary",
            Self::Accent => "status-accent",
            Self::Info => "status-info",
            Self::Success => "status-success",
            Self::Warning => "status-warning",
            Self::Error => "status-error",
        }
    }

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
    pub fn checkbox(self) -> &'static str {
        match self {
            Self::ExtraSmall => "checkbox-xs",
            Self::Small => "checkbox-sm",
            Self::Medium => "checkbox-md",
            Self::Large => "checkbox-lg",
            Self::ExtraLarge => "checkbox-xl",
        }
    }

    pub fn radio(self) -> &'static str {
        match self {
            Self::ExtraSmall => "radio-xs",
            Self::Small => "radio-sm",
            Self::Medium => "radio-md",
            Self::Large => "radio-lg",
            Self::ExtraLarge => "radio-xl",
        }
    }

    pub fn toggle(self) -> &'static str {
        match self {
            Self::ExtraSmall => "toggle-xs",
            Self::Small => "toggle-sm",
            Self::Medium => "toggle-md",
            Self::Large => "toggle-lg",
            Self::ExtraLarge => "toggle-xl",
        }
    }

    pub fn range(self) -> &'static str {
        match self {
            Self::ExtraSmall => "range-xs",
            Self::Small => "range-sm",
            Self::Medium => "range-md",
            Self::Large => "range-lg",
            Self::ExtraLarge => "range-xl",
        }
    }

    pub fn select(self) -> &'static str {
        match self {
            Self::ExtraSmall => "select-xs",
            Self::Small => "select-sm",
            Self::Medium => "select-md",
            Self::Large => "select-lg",
            Self::ExtraLarge => "select-xl",
        }
    }

    pub fn textarea(self) -> &'static str {
        match self {
            Self::ExtraSmall => "textarea-xs",
            Self::Small => "textarea-sm",
            Self::Medium => "textarea-md",
            Self::Large => "textarea-lg",
            Self::ExtraLarge => "textarea-xl",
        }
    }

    pub fn file_input(self) -> &'static str {
        match self {
            Self::ExtraSmall => "file-input-xs",
            Self::Small => "file-input-sm",
            Self::Medium => "file-input-md",
            Self::Large => "file-input-lg",
            Self::ExtraLarge => "file-input-xl",
        }
    }

    pub fn otp(self) -> &'static str {
        match self {
            Self::ExtraSmall => "otp-xs",
            Self::Small => "otp-sm",
            Self::Medium => "otp-md",
            Self::Large => "otp-lg",
            Self::ExtraLarge => "otp-xl",
        }
    }

    pub fn rating(self) -> &'static str {
        match self {
            Self::ExtraSmall => "rating-xs",
            Self::Small => "rating-sm",
            Self::Medium => "rating-md",
            Self::Large => "rating-lg",
            Self::ExtraLarge => "rating-xl",
        }
    }

    pub fn loading(self) -> &'static str {
        match self {
            Self::ExtraSmall => "loading-xs",
            Self::Small => "loading-sm",
            Self::Medium => "loading-md",
            Self::Large => "loading-lg",
            Self::ExtraLarge => "loading-xl",
        }
    }

    pub fn status(self) -> &'static str {
        match self {
            Self::ExtraSmall => "status-xs",
            Self::Small => "status-sm",
            Self::Medium => "status-md",
            Self::Large => "status-lg",
            Self::ExtraLarge => "status-xl",
        }
    }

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
