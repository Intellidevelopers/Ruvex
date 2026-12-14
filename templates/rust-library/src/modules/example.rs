/// Format a greeting for display by library consumers.
pub fn greet(name: &str) -> String {
    crate::greet(name.trim())
}
