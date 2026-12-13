//! DaisyUI hero composition. See the live docs for complete examples.

styled_component!(Hero, HeroProps, hero, section, "hero", HeroVariant {
    Default => "",
});

styled_component!(HeroContent, HeroContentProps, hero_content, div, "hero-content", HeroContentVariant {
    Default => "",
});

styled_component!(HeroOverlay, HeroOverlayProps, hero_overlay, div, "hero-overlay", HeroOverlayVariant {
    Default => "",
});
