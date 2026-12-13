//! DaisyUI label composition. See the live docs for complete examples.

styled_component!(Label, LabelProps, label, label, "label", LabelVariant {
    Default => "",
});

styled_component!(FloatingLabel, FloatingLabelProps, floating_label, label, "floating-label", FloatingLabelVariant {
    Default => "",
});
