//! DaisyUI mockup-browser composition. See the live docs for complete examples.

styled_component!(MockupBrowser, MockupBrowserProps, mockup_browser, div, "mockup-browser", MockupBrowserVariant {
    Default => "",
});

styled_component!(MockupBrowserToolbar, MockupBrowserToolbarProps, mockup_browser_toolbar, div, "mockup-browser-toolbar", MockupBrowserToolbarVariant {
    Default => "",
});
