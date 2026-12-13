//! DaisyUI divider composition. See the live docs for complete examples.

styled_component!(Divider, DividerProps, divider, div, "divider", DividerVariant {
    Neutral => "divider-neutral",
    Primary => "divider-primary",
    Secondary => "divider-secondary",
    Accent => "divider-accent",
    Success => "divider-success",
    Warning => "divider-warning",
    Info => "divider-info",
    Error => "divider-error",
    Vertical => "divider-vertical",
    Horizontal => "divider-horizontal",
    Start => "divider-start",
    End => "divider-end",
});
