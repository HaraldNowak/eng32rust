//! Eng32 Rust translation crate.

pub mod primitives;
pub mod collections;
pub mod polygon;
pub mod bsp;
pub mod world;
pub mod light;
pub mod room;
pub mod door;
pub mod r#dyn;
pub mod player;
pub mod gmain;
pub mod render;
pub mod render_pipeline;
pub mod texture;

#[cfg(test)]
mod bsp_tests;
#[cfg(test)]
mod polygon_tests;
#[cfg(test)]
mod bsp_edge_tests;
#[cfg(test)]
mod polygon_edge_tests;
