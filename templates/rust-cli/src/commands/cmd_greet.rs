pub(super) fn run(args: &[String]) -> Result<String, &'static str> {
    match args {
        [] => crate::greeting::greeting("world"),
        [name] => crate::greeting::greeting(name),
        _ => Err("expected at most one name"),
    }
}
