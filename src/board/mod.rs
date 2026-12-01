pub trait Board {
    #[must_use]
    fn init(dtb: usize) -> bool;

    fn shutdown() -> !;

    const KERNEL_LOAD_ADDR: usize;
    const UART_BASE: usize;
}


#[cfg(board = "qemu-a72")]
mod qemu_a72;
#[cfg(board = "rpi4")]
mod rpi4;

#[cfg(board = "qemu-a72")]
pub use qemu_a72::QemuA72 as Current;
#[cfg(board = "rpi4")]
pub use rpi4::Rpi4 as Current;
