//! DaisyUI timeline composition. See the live docs for complete examples.

styled_component!(Timeline, TimelineProps, timeline, ul, "timeline", TimelineVariant {
    SnapIcon => "timeline-snap-icon",
    Compact => "timeline-compact",
    Vertical => "timeline-vertical",
    Horizontal => "timeline-horizontal",
});

styled_component!(TimelineItem, TimelineItemProps, timeline_item, li, "", TimelineItemVariant {
    Default => "",
});

styled_component!(TimelineStart, TimelineStartProps, timeline_start, div, "timeline-start", TimelineStartVariant {
    Box => "timeline-box",
});

styled_component!(TimelineMiddle, TimelineMiddleProps, timeline_middle, div, "timeline-middle", TimelineMiddleVariant {
    Default => "",
});

styled_component!(TimelineEnd, TimelineEndProps, timeline_end, div, "timeline-end", TimelineEndVariant {
    Box => "timeline-box",
});
