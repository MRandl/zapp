use std::{env, fs, path::Path};

const BOARDS: &[&str] = &["qemu-a72", "rpi4"];
const DEFAULT_BOARD: &str = "qemu-a72";

fn main() {
    println!("cargo:rerun-if-env-changed=BOARD");
    let board = env::var("BOARD").unwrap_or_else(|_| DEFAULT_BOARD.to_owned());
    if !BOARDS.contains(&board.as_str()) {
        panic!("unknown BOARD={board:?}, expected one of {BOARDS:?}");
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out_dir = env::var("OUT_DIR").unwrap();
    let script = root.join("link.ld");
    let board_script = root
        .join("src/board")
        .join(format!("{}.ld", board.replace('-', "_")));
    println!("cargo:rerun-if-changed={}", script.display());
    println!("cargo:rerun-if-changed={}", board_script.display());
    fs::copy(&board_script, Path::new(&out_dir).join("board.ld"))
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", board_script.display()));
    println!("cargo:rustc-link-arg-bins=-L{out_dir}");
    println!("cargo:rustc-link-arg-bins=-T{}", script.display());
    let values = BOARDS.iter().map(|b| format!("{b:?}")).collect::<Vec<_>>();
    println!(
        "cargo:rustc-check-cfg=cfg(board, values({}))",
        values.join(", ")
    );
    println!("cargo:rustc-cfg=board={board:?}");
}
