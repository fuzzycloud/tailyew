//! DaisyUI steps composition. See the live docs for complete examples.

styled_component!(Steps, StepsProps, steps, ol, "steps", StepsVariant {
    Vertical => "steps-vertical",
    Horizontal => "steps-horizontal",
});

styled_component!(Step, StepProps, step, li, "step", StepVariant {
    Neutral => "step-neutral",
    Primary => "step-primary",
    Secondary => "step-secondary",
    Accent => "step-accent",
    Info => "step-info",
    Success => "step-success",
    Warning => "step-warning",
    Error => "step-error",
});

styled_component!(StepIcon, StepIconProps, step_icon, span, "step-icon", StepIconVariant {
    Default => "",
});
