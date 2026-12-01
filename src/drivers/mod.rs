#![allow(dead_code)] 
// drivers for specific hardware should be accessible to 
// whoever wants them, but they are often not used, as a 
// specific board only has so much hardware. 
// We therefore allow unused drivers.

pub mod bcm2835_pm;
pub mod pl011;
