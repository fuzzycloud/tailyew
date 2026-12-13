//! DaisyUI chat composition. See the live docs for complete examples.

styled_component!(Chat, ChatProps, chat, div, "chat", ChatVariant {
    Start => "chat-start",
    End => "chat-end",
});

styled_component!(ChatImage, ChatImageProps, chat_image, div, "chat-image avatar", ChatImageVariant {
    Default => "",
});

styled_component!(ChatHeader, ChatHeaderProps, chat_header, div, "chat-header", ChatHeaderVariant {
    Default => "",
});

styled_component!(ChatBubble, ChatBubbleProps, chat_bubble, div, "chat-bubble", ChatBubbleVariant {
    Neutral => "chat-bubble-neutral",
    Primary => "chat-bubble-primary",
    Secondary => "chat-bubble-secondary",
    Accent => "chat-bubble-accent",
    Info => "chat-bubble-info",
    Success => "chat-bubble-success",
    Warning => "chat-bubble-warning",
    Error => "chat-bubble-error",
});

styled_component!(ChatFooter, ChatFooterProps, chat_footer, div, "chat-footer", ChatFooterVariant {
    Default => "",
});
