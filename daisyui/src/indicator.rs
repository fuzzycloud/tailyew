//! DaisyUI indicator composition. See the live docs for complete examples.

styled_component!(Indicator, IndicatorProps, indicator, div, "indicator", IndicatorVariant {
    Default => "",
});

styled_component!(IndicatorItem, IndicatorItemProps, indicator_item, span, "indicator-item", IndicatorItemVariant {
    Start => "indicator-start",
    Center => "indicator-center",
    End => "indicator-end",
    Top => "indicator-top",
    Middle => "indicator-middle",
    Bottom => "indicator-bottom",
});
