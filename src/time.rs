use core::{
    fmt,
    sync::atomic::{AtomicU64, Ordering},
};

use crate::arch::timer;
use crate::irq::{self, IrqError, Line};

static PERIOD: AtomicU64 = AtomicU64::new(0);
static DEADLINE: AtomicU64 = AtomicU64::new(0);
static TICKS: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum TimeError {
    NoFrequency,
    BadRate(u64),
    Irq(IrqError),
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFrequency => write!(f, "the timer has no frequency set"),
            Self::BadRate(hz) => write!(f, "cannot tick at {hz} Hz"),
            Self::Irq(err) => write!(f, "{err}"),
        }
    }
}

pub fn start_periodic(line: Line, hz: u64) -> Result<(), TimeError> {
    let freq = timer::frequency();
    if freq == 0 {
        return Err(TimeError::NoFrequency);
    }
    let period = match freq.checked_div(hz) {
        Some(period) if period > 0 => period,
        _ => return Err(TimeError::BadRate(hz)),
    };
    PERIOD.store(period, Ordering::Relaxed);
    irq::register(line, on_tick).map_err(TimeError::Irq)?;

    let deadline = timer::now() + period;
    DEADLINE.store(deadline, Ordering::Relaxed);
    timer::set_deadline(deadline);
    Ok(())
}

pub fn stop() {
    timer::disarm();
}

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

fn on_tick(_: Line) {
    let period = PERIOD.load(Ordering::Relaxed);
    let now = timer::now();
    let mut deadline = DEADLINE.load(Ordering::Relaxed) + period;
    if deadline <= now {
        deadline = now + period;
    }
    DEADLINE.store(deadline, Ordering::Relaxed);
    timer::set_deadline(deadline);
    TICKS.fetch_add(1, Ordering::Relaxed);
}
