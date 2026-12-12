use std::{env, path::Path};

fn main() {
    let root = env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory");
    let root = Path::new(&root);
    let local = root.join("openapi.yaml");
    let schema = if local.is_file() {
        local
    } else {
        root.join("../../docs/openapi.yaml")
    };
    println!("cargo:rerun-if-changed={}", schema.display());
    println!("cargo:rustc-env=RUVEX_OPENAPI_PATH={}", schema.display());
}
