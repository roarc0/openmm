//! EVT event dispatch: queue, scripting engine, and side-effect handlers.

pub(crate) mod casting;
pub(crate) mod chest;
pub(crate) mod event_handlers;
pub mod events;
pub(crate) mod gear;
mod guild;
pub(crate) mod hive;
pub(crate) mod houses;
pub(crate) mod item_magic;
pub(crate) mod reactions;
pub(crate) mod rest;
pub mod scripting;
pub(crate) mod shop;
pub(crate) mod skills;
pub(crate) mod travel;

pub use events::{GENERATED_NPC_ID_BASE, MapEvents, load_map_events};
pub use scripting::{EventDispatchPlugin, EventQueue};
