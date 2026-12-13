//! DaisyUI stack composition. See the live docs for complete examples.

styled_component!(Stack, StackProps, stack, div, "stack", StackVariant {
    Top => "stack-top",
    Bottom => "stack-bottom",
    Start => "stack-start",
    End => "stack-end",
});
