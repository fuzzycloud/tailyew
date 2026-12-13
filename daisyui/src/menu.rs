//! DaisyUI menu composition. See the live docs for complete examples.

styled_component!(Menu, MenuProps, menu, ul, "menu", MenuVariant {
    Paged => "menu-paged",
    ExtraSmall => "menu-xs",
    Small => "menu-sm",
    Medium => "menu-md",
    Large => "menu-lg",
    ExtraLarge => "menu-xl",
    Vertical => "menu-vertical",
    Horizontal => "menu-horizontal",
});

styled_component!(MenuTitle, MenuTitleProps, menu_title, li, "menu-title", MenuTitleVariant {
    Default => "",
});

styled_component!(MenuItem, MenuItemProps, menu_item, li, "", MenuItemVariant {
    Disabled => "menu-disabled",
});

styled_component!(MenuDropdown, MenuDropdownProps, menu_dropdown, ul, "menu-dropdown", MenuDropdownVariant { Show => "menu-dropdown-show" });
