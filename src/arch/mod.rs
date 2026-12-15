#[cfg(target_arch = "aarch64")]
pub mod arm64;
#[cfg(target_arch = "aarch64")]
use arm64 as current;

#[cfg(not(target_arch = "aarch64"))]
compile_error!("zapp does not support this architecture");

pub use current::cpu::{
    disable_interrupts, enable_interrupts, halt_loop, wait_for_interrupt, without_interrupts,
};

pub mod exceptions {
    pub use super::current::exceptions::{ExceptionInfo, init};
}

pub mod timer {
    pub use super::current::timer::{disarm, frequency, now, set_deadline};
}
