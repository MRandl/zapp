pub trait Board {
    #[must_use]
    fn init(dtb : usize) -> bool;

    fn shutdown() -> !;
    
    const KERNEL_LOAD_ADDR: usize;
    const UART_BASE: usize;
}
