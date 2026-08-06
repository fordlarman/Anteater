use crate::modules;
use std::{io, process::exit};

pub enum AvailableCmds {
    Help,
    Run,
    Quit,
}

pub struct InputError;

impl AvailableCmds {
    pub fn from_inputs(s: &str) -> Result<AvailableCmds, InputError> {
        match s {
            "help" => Ok(AvailableCmds::Help),
            "run" => Ok(AvailableCmds::Run),
            "q" => Ok(AvailableCmds::Quit),
            _ => Err(InputError),
        }
    }
}

//Main Menu Loop
pub fn menu(path: &str) {
    let mut user_input = String::new(); // Assigns user input to String type.

    println!("\n ➔ Enter Command:");
    // Take input from user.
    io::stdin().read_line(&mut user_input).unwrap();

    let trimmed_input = user_input.trim(); // trim input for enum matching

    //Compare input to available commands.
    match AvailableCmds::from_inputs(trimmed_input) {
        Ok(available_cmds) => match available_cmds {
            AvailableCmds::Help => println!(
                "\n You selected 'help', Here are the available commands:\n [-] help\n [-] run \n [-] q [quit]\n"
            ),
            AvailableCmds::Run => modules::run::run(path),
            AvailableCmds::Quit => {
                println!("\n  [!] Quitting!");
                exit(0);
            }
        },
        Err(_) => println!(" Invalid Command\n"),
    }
}
