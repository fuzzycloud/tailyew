//! DaisyUI table composition. See the live docs for complete examples.

styled_component!(Table, TableProps, table, table, "table", TableVariant {
    Zebra => "table-zebra",
    PinRows => "table-pin-rows",
    PinCols => "table-pin-cols",
    ExtraSmall => "table-xs",
    Small => "table-sm",
    Medium => "table-md",
    Large => "table-lg",
    ExtraLarge => "table-xl",
});
