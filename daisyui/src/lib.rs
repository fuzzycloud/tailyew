//! Typed DaisyUI 5 wrappers for Yew 0.23.
//!
//! Button, Badge, Alert, Card, and TextInput have supported typed APIs.
//! Other modules are legacy wrappers; see the project README for their status.
//! Consumers must generate DaisyUI CSS and scan this crate's source files.

pub mod alert;
pub mod avatar;
pub mod badge;
pub mod button;
pub mod card;
pub mod carousel;
pub mod collapse;
pub mod divider;
pub mod drawer;
pub mod dropdown;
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
pub mod theme;
pub mod toggle;
pub mod tooltip;

pub mod prelude {
    pub use crate::alert::*;
    pub use crate::avatar::*;
    pub use crate::badge::*;
    pub use crate::button::*;
    pub use crate::card::*;
    pub use crate::carousel::*;
    pub use crate::collapse::*;
    pub use crate::divider::*;
    pub use crate::drawer::*;
    pub use crate::dropdown::*;
    pub use crate::indicator::*;
    pub use crate::link::*;
    pub use crate::menu::*;
    pub use crate::modal::*;
    pub use crate::nav::*;
    pub use crate::radio::*;
    pub use crate::select::*;
    pub use crate::step::*;
    pub use crate::tab::*;
    pub use crate::table::*;
    pub use crate::text_input::*;
    pub use crate::textarea::*;
    pub use crate::theme::*;
    pub use crate::toggle::*;
    pub use crate::tooltip::*;
}

pub use theme::{Color, Size};
