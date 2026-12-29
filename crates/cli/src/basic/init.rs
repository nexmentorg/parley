use owo_colors::OwoColorize;
use parley_api_core::{
    init::{configure_dir, create_parent_folder},
    types::{ParleyError, ParleySuccess},
};

// this is the init function which just runs the init and configure_dir fn from core library
pub fn init_parley(name: String, force: bool) {
    match create_parent_folder(force) {
        Ok(ParleySuccess::InitSuccess(msg)) => {
            println!("{}", msg.bright_green());
            match configure_dir(name) {
                Ok(ParleySuccess::InitSuccess(msg)) => println!("{}", msg.bright_green()),
                Err(ParleyError::InitError(msg)) => println!("{}", msg.bright_red()),
                Err(ParleyError::FileIo(msg)) => println!("{}", msg.bright_red()),
                _ => {}
            }
        }
        Err(err) => match err {
            ParleyError::InitError(msg) => println!("{}", msg.bright_red()),
            ParleyError::FileIo(msg) => println!("{}", msg.bright_red()),
            _ => {}
        },
        _ => {}
    }
}
