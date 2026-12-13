use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <div class="w-full">
        <Chat variants={vec![ChatVariant::Start]}>
        <ChatHeader>{"Alex"}<time class="ml-2 text-xs">{"10:42"}</time>
        </ChatHeader>
        <ChatBubble variants={vec![ChatBubbleVariant::Primary]}>{"The build is ready."}</ChatBubble>
        <ChatFooter>{"Delivered"}</ChatFooter>
        </Chat>
        <Chat variants={vec![ChatVariant::End]}>
        <ChatHeader>{"You"}</ChatHeader>
        <ChatBubble>{"All checks passed. Let’s ship it."}</ChatBubble>
        </Chat>
        </div>
    }
}
