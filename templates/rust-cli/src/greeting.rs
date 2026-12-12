pub fn greeting(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        return Err("name must not be empty");
    }
    Ok(format!("Hello, {name}!"))
}
