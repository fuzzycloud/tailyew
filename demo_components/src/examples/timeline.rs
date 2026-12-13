use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Timeline variants={vec![TimelineVariant::Vertical]}>
        <TimelineItem>
        <TimelineStart>{"Plan"}</TimelineStart>
        <TimelineMiddle>{"✓"}</TimelineMiddle>
        <TimelineEnd>{"Choose the component API"}</TimelineEnd>
        <hr />
        </TimelineItem>
        <TimelineItem>
        <hr />
        <TimelineStart>{"Build"}</TimelineStart>
        <TimelineMiddle>{"✓"}</TimelineMiddle>
        <TimelineEnd>{"Implement and test"}</TimelineEnd>
        <hr />
        </TimelineItem>
        <TimelineItem>
        <hr />
        <TimelineStart>{"Ship"}</TimelineStart>
        <TimelineMiddle>{"✓"}</TimelineMiddle>
        <TimelineEnd>{"Deploy the documentation"}</TimelineEnd>
        </TimelineItem>
        </Timeline>
    }
}
