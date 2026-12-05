use clap::Parser;

use crate::input::LangCli;

mod input;

fn main() {
    let input = LangCli::parse();

    println!("{:?}", input);
}
