mod mmio;

pub use mmio::{Mmio, MmioSlot};

#[cfg(feature = "driver-bcm2835-pm")]
pub mod bcm2835_pm;
#[cfg(feature = "driver-pl011")]
pub mod pl011;
