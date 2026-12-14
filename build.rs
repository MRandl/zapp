use std::{env, fs, path::Path};

fn main() {
    let boards: Vec<String> = env::vars()
        .filter_map(|(key, _)| {
            key.strip_prefix("CARGO_FEATURE_BOARD_")
                .map(str::to_lowercase)
        })
        .collect();
    let board = match boards.as_slice() {
        [board] => board,
        [] => panic!("no board selected: enable exactly one `board-*` feature"),
        _ => panic!(
            "several boards selected ({boards:?}): enable exactly one `board-*` feature, \
             with --no-default-features if it is not the default one"
        ),
    };

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest_dir);
    let out_dir = env::var("OUT_DIR").unwrap();
    let script = root.join("link.ld");
    let board_script = root.join("src/board").join(format!("{board}.ld"));
    println!("cargo:rerun-if-changed={}", script.display());
    println!("cargo:rerun-if-changed={}", board_script.display());
    fs::copy(&board_script, Path::new(&out_dir).join("board.ld"))
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", board_script.display()));
    println!("cargo:rustc-link-arg-bins=-L{out_dir}");
    println!("cargo:rustc-link-arg-bins=-T{}", script.display());
}
