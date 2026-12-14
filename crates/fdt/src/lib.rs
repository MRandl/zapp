#![cfg_attr(not(test), no_std)]

mod blob;
mod bytes;
mod interrupts;
mod node;
mod path;
mod reg;
mod tree;

#[cfg(test)]
mod fixtures;

pub use blob::Fdt;
pub use interrupts::{InterruptSpec, MAX_INTERRUPT_CELLS};
pub use node::Node;
pub use path::NodePath;
pub use reg::Reg;
