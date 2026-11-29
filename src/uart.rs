use crate::board::{Board, Current};
use crate::drivers::pl011::Pl011;

pub fn console() -> Pl011 {
    unsafe { Pl011::new(Current::UART_BASE) }
}
