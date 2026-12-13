//! DaisyUI list composition. See the live docs for complete examples.

styled_component!(List, ListProps, list, ul, "list", ListVariant {
    ColWrap => "list-col-wrap",
    ColGrow => "list-col-grow",
});

styled_component!(ListRow, ListRowProps, list_row, li, "list-row", ListRowVariant {
    Default => "",
});
