//! DaisyUI carousel composition. See the live docs for complete examples.

styled_component!(Carousel, CarouselProps, carousel, div, "carousel", CarouselVariant {
    Start => "carousel-start",
    Center => "carousel-center",
    End => "carousel-end",
    Horizontal => "carousel-horizontal",
    Vertical => "carousel-vertical",
});

styled_component!(CarouselItem, CarouselItemProps, carousel_item, div, "carousel-item", CarouselItemVariant {
    Default => "",
});
