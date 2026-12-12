use anyhow::Result;
use serde_json::json;
use std::{collections::BTreeMap, fs, hint::black_box, time::Instant};

fn main() -> Result<()> {
    let root = tempfile::tempdir()?;
    let source = root.path().join("template");
    fs::create_dir(&source)?;
    fs::write(
        source.join("ruvex.toml"),
        "manifest_version = 1\n[template]\nid = 'bench'\nname = 'Benchmark'\ndescription = 'Benchmark fixture'\nversion = '1.0.0'\nlanguage = 'text'\n",
    )?;
    let content = "Project {{ project_name }}\n".repeat(16);
    let values = BTreeMap::from([("project_name".to_owned(), json!("example"))]);
    for index in 0..32 {
        fs::write(source.join(format!("file-{index}.txt")), &content)?;
    }
    let start = Instant::now();
    for _ in 0..1000 {
        black_box(ruvex_template::render(
            black_box(&content),
            black_box(&values),
        )?);
    }
    println!("render: {:?} per 16-field document", start.elapsed() / 1000);
    let start = Instant::now();
    for index in 0..10 {
        let destination = root.path().join(format!("project-{index}"));
        ruvex_generator::generate(&source, &destination, &values)?;
    }
    println!("generation: {:?} per 32-file project", start.elapsed() / 10);
    Ok(())
}
