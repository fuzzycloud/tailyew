//! DaisyUI toast composition. See the live docs for complete examples.

styled_component!(Toast, ToastProps, toast, div, "toast", ToastVariant {
    Start => "toast-start",
    Center => "toast-center",
    End => "toast-end",
    Top => "toast-top",
    Middle => "toast-middle",
    Bottom => "toast-bottom",
});
