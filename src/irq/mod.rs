use core::fmt;

use crate::sync::Once;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line(pub u32);

pub struct Pending {
    pub line: Line,
    #[allow(dead_code)]
    pub ack: u32,
}

pub trait Controller: Sync {
    fn enable(&self, line: Line);
    fn disable(&self, line: Line);
    fn claim(&self) -> Option<Pending>;
    fn complete(&self, pending: Pending);
}

pub type Handler = fn(Line);

#[derive(Debug)]
pub enum IrqError {
    AlreadyInstalled,
    NoController,
    AlreadyRegistered(Line),
    TableFull,
}

impl fmt::Display for IrqError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyInstalled => write!(f, "an interrupt controller is already installed"),
            Self::NoController => write!(f, "no interrupt controller installed"),
            Self::AlreadyRegistered(line) => write!(f, "irq line {} already has a handler", line.0),
            Self::TableFull => write!(f, "irq handler table is full"),
        }
    }
}

struct Entry {
    line: Line,
    handler: Handler,
}

const MAX_HANDLERS: usize = 32;

static CONTROLLER: Once<&'static dyn Controller> = Once::new();
static HANDLERS: [Once<Entry>; MAX_HANDLERS] = [const { Once::new() }; MAX_HANDLERS];

pub fn install(controller: &'static dyn Controller) -> Result<(), IrqError> {
    CONTROLLER
        .set(controller)
        .map(|_| ())
        .map_err(|_| IrqError::AlreadyInstalled)
}

fn controller() -> Result<&'static dyn Controller, IrqError> {
    CONTROLLER.get().copied().ok_or(IrqError::NoController)
}

fn handler(line: Line) -> Option<Handler> {
    HANDLERS
        .iter()
        .filter_map(Once::get)
        .find(|entry| entry.line == line)
        .map(|entry| entry.handler)
}

pub fn register(line: Line, handler_fn: Handler) -> Result<(), IrqError> {
    let controller = controller()?;
    if handler(line).is_some() {
        return Err(IrqError::AlreadyRegistered(line));
    }
    let mut entry = Entry {
        line,
        handler: handler_fn,
    };
    for slot in &HANDLERS {
        match slot.set(entry) {
            Ok(_) => {
                controller.enable(line);
                return Ok(());
            }
            Err(rejected) => entry = rejected,
        }
    }
    Err(IrqError::TableFull)
}

pub fn dispatch() {
    let Ok(controller) = controller() else {
        return;
    };
    while let Some(pending) = controller.claim() {
        match handler(pending.line) {
            Some(handler) => handler(pending.line),
            None => controller.disable(pending.line),
        }
        controller.complete(pending);
    }
}
