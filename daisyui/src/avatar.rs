//! DaisyUI avatar composition. See the live docs for complete examples.

styled_component!(Avatar, AvatarProps, avatar, div, "avatar", AvatarVariant {
    Online => "avatar-online",
    Offline => "avatar-offline",
    Placeholder => "avatar-placeholder",
});

styled_component!(AvatarGroup, AvatarGroupProps, avatar_group, div, "avatar-group", AvatarGroupVariant {
    Default => "",
});
