pub trait Board {
    fn shutdown() -> !;
    const UART_BASE: usize;
}
