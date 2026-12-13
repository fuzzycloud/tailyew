//! DaisyUI footer composition. See the live docs for complete examples.

styled_component!(Footer, FooterProps, footer, footer, "footer", FooterVariant {
    Center => "footer-center",
    Horizontal => "footer-horizontal",
    Vertical => "footer-vertical",
});

styled_component!(FooterTitle, FooterTitleProps, footer_title, h3, "footer-title", FooterTitleVariant {
    Default => "",
});
