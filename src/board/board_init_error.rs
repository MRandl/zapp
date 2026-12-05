use core::fmt::{self, Display};

#[derive(Debug)]
pub enum BoardInitError {
    NoDeviceTree(usize),
    MissingDevice(&'static str),
    WrongMachine(&'static str),
}

impl Display for BoardInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDeviceTree(addr) => write!(f, "no valid device tree at {addr:#x}"),
            Self::MissingDevice(what) => write!(f, "no usable {what} in the device tree"),
            Self::WrongMachine(machine) => write!(f, "device tree is not for a {machine} machine"),
        }
    }
}
