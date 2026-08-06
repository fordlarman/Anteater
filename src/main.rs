//! # Anteater
//!
//! Application entry point.
pub mod modules;
use std::env;

fn main() {
    // Show banner
    modules::startup::banner();

    let args: Vec<String> = env::args().collect();

    println!("\n  Filepath: {}", &args[1]);

    //Get File path from user
    //let mut str_path: String = String::new();
    //println!("\n > Enter File Path:\n");
    //io::stdin().read_line(&mut str_path).unwrap(); // need to trim as readline keeps new line.

    let trim_path = &args[1].trim();

    //Validate file path
    modules::inputval::file_exists(trim_path);

    //If checks pass run commands
    modules::commands::menu(trim_path);
}
