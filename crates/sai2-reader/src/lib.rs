//! Discover a running PaintTool SAI 2 instance and read its composited canvases.

pub mod connection;
pub mod process;
pub mod sai;

pub use connection::{Connection, ConnectionError};
pub use process::ProcessMemory;
pub use sai::{canvas::Canvas, reader::Reader};

#[cfg(test)]
mod test_fixture;
