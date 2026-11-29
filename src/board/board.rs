pub trait Board {
    fn shutdown() -> !;
    const KERNEL_LOAD_ADDR: usize;
    const UART_BASE: usize;
}
