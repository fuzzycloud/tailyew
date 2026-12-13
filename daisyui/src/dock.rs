//! DaisyUI dock composition. See the live docs for complete examples.

styled_component!(Dock, DockProps, dock, nav, "dock", DockVariant {
    ExtraSmall => "dock-xs",
    Small => "dock-sm",
    Medium => "dock-md",
    Large => "dock-lg",
    ExtraLarge => "dock-xl",
});

styled_component!(DockLabel, DockLabelProps, dock_label, span, "dock-label", DockLabelVariant {
    Default => "",
});
