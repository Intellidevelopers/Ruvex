mod cmd_greet;
// ruvex:modules

type Handler = fn(&[String]) -> Result<String, &'static str>;

pub const COMMANDS: &[(&str, Handler)] = &[
    ("greet", cmd_greet::run),
    // ruvex:commands
];
