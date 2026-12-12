use std::{env, fs, io, path::Path};

fn unpack_directory(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            unpack_directory(&entry.path(), &destination.join(name))?;
        } else if kind.is_file() {
            let original = name
                .to_str()
                .and_then(|n| n.strip_suffix(".ruvex-asset"))
                .ok_or_else(|| io::Error::other("unexpected packaged template filename"))?;
            fs::copy(entry.path(), destination.join(original))?;
        } else {
            return Err(io::Error::other("invalid packaged template entry"));
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let root = env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory");
    let root = Path::new(&root);
    let packaged = root.join("packaged-templates");
    let directory = if packaged.is_dir() {
        println!("cargo:rerun-if-changed={}", packaged.display());
        // Cargo excludes nested crates from .crate archives. Restore their real filenames
        // only in Cargo's private build directory before include_dir embeds them.
        let out = env::var_os("OUT_DIR").expect("Cargo build directory");
        let directory = Path::new(&out).join("ruvex-builtins");
        if directory.exists() {
            fs::remove_dir_all(&directory)?;
        }
        unpack_directory(&packaged, &directory)?;
        directory
    } else {
        let directory = root.join("../../templates");
        println!("cargo:rerun-if-changed={}", directory.display());
        directory
    };
    println!("cargo:rustc-env=RUVEX_BUILTIN_DIR={}", directory.display());
    Ok(())
}
