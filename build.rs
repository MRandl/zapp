use std::{env, path::Path};

const BOARDS: &[&str] = &["qemu-a72", "rpi4"];
const DEFAULT_BOARD: &str = "qemu-a72";

fn main() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("link.ld");
    println!("cargo:rerun-if-changed={}", script.display());
    println!("cargo:rustc-link-arg-bins=-T{}", script.display());

    println!("cargo:rerun-if-env-changed=BOARD");
    let board = env::var("BOARD").unwrap_or_else(|_| DEFAULT_BOARD.to_owned());
    if !BOARDS.contains(&board.as_str()) {
        panic!("unknown BOARD={board:?}, expected one of {BOARDS:?}");
    }
    let values = BOARDS.iter().map(|b| format!("{b:?}")).collect::<Vec<_>>();
    println!(
        "cargo:rustc-check-cfg=cfg(board, values({}))",
        values.join(", ")
    );
    println!("cargo:rustc-cfg=board={board:?}");
}
