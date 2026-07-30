//! # Anteater
//!
//! Application entry point.
use std::io;
pub mod modules;

fn main() {
    // Show banner
    modules::startup::banner();

    //Get File path from user
    let mut str_path: String = String::new();
    println!("\n > Enter File Path:\n");
    io::stdin().read_line(&mut str_path).unwrap(); // need to trim as readline keeps new line.
    let trim_path = str_path.trim();

    //Validate file path
    modules::inputval::file_exists(trim_path);
    modules::inputval::filesize(trim_path);

    //If checks pass run commands
    modules::commands::menu(trim_path);
}
