//! DaisyUI stat composition. See the live docs for complete examples.

styled_component!(Stats, StatsProps, stats, div, "stats", StatsVariant {
    Horizontal => "stats-horizontal",
    Vertical => "stats-vertical",
});

styled_component!(Stat, StatProps, stat, div, "stat", StatVariant {
    Default => "",
});

styled_component!(StatTitle, StatTitleProps, stat_title, div, "stat-title", StatTitleVariant {
    Default => "",
});

styled_component!(StatValue, StatValueProps, stat_value, div, "stat-value", StatValueVariant {
    Default => "",
});

styled_component!(StatDesc, StatDescProps, stat_desc, div, "stat-desc", StatDescVariant {
    Default => "",
});

styled_component!(StatFigure, StatFigureProps, stat_figure, div, "stat-figure", StatFigureVariant {
    Default => "",
});

styled_component!(StatActions, StatActionsProps, stat_actions, div, "stat-actions", StatActionsVariant {
    Default => "",
});
