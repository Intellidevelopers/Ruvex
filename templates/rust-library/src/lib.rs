mod greeting;
pub mod modules;
pub use greeting::greet;

#[cfg(test)]
mod tests {
    #[test]
    fn greets() {
        assert_eq!(super::greet("world"), "Hello, world!");
    }
}
