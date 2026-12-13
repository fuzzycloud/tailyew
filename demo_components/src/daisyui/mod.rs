pub mod alert;
pub mod avatar;
pub mod badge;
pub mod button;
pub mod card;
pub mod carousel;
pub mod collapse;
pub mod display_helper;
pub mod divider;
pub mod drawer;
pub mod dropdown;
pub mod home;
pub mod indicator;
pub mod link;
pub mod menu;
pub mod modal;
pub mod nav;
pub mod radio;
pub mod select;
pub mod step;
pub mod tab;
pub mod table;
pub mod text_input;
pub mod textarea;
pub mod toggle;
pub mod tooltip;

/// Namespaced demos avoid ambiguous re-exports of each module's `Demo` type.
pub mod prelude {
    pub use super::display_helper::*;
    pub use super::{
        alert, avatar, badge, button, card, carousel, collapse, divider, drawer, dropdown, home,
        indicator, link, menu, modal, nav, radio, select, step, tab, table, text_input, textarea,
        toggle, tooltip,
    };
}
