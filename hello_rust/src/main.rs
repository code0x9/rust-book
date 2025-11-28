use ferris_says::say;
use std::io::{BufWriter, stdout};

fn main() {
    let stdout = stdout();
    let message = "Hello fellow Rustaceans!";
    let width = message.chars().count();

    let writer = BufWriter::new(stdout.lock());
    say(message, width, writer).unwrap();
}
