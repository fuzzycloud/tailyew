//! DaisyUI navbar composition. See the live docs for complete examples.

styled_component!(Navbar, NavbarProps, navbar, nav, "navbar", NavbarVariant {
    Default => "",
});

styled_component!(NavbarStart, NavbarStartProps, navbar_start, div, "navbar-start", NavbarStartVariant {
    Default => "",
});

styled_component!(NavbarCenter, NavbarCenterProps, navbar_center, div, "navbar-center", NavbarCenterVariant {
    Default => "",
});

styled_component!(NavbarEnd, NavbarEndProps, navbar_end, div, "navbar-end", NavbarEndVariant {
    Default => "",
});
