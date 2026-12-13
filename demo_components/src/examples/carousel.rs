use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Carousel variants={vec![CarouselVariant::Center]} class="w-full gap-4 rounded-box" aria_label="Landscape gallery" tabindex={0}>
        <CarouselItem class="w-64">
        <img src="assets/forest.svg" width="320" height="200" alt="Illustrated green forest" />
        </CarouselItem>
        <CarouselItem class="w-64">
        <img src="assets/ocean.svg" width="320" height="200" alt="Illustrated blue ocean" />
        </CarouselItem>
        <CarouselItem class="w-64">
        <img src="assets/sunset.svg" width="320" height="200" alt="Illustrated orange sunset" />
        </CarouselItem>
        </Carousel>
    }
}
