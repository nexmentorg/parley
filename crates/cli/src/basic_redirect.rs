use owo_colors::OwoColorize;
use parley_api_core::{
    init::{configure_dir, init},
    types::{ParleyError, ParleySuccess},
};

pub fn init_parley(name: String, force: bool) {
    match init(force) {
        Ok(succ) => match succ {
            ParleySuccess::InitSuccess(msg) => println!("{}", msg.bright_green()),
        },
        Err(err) => match err {
            ParleyError::InitError(msg) => println!("{}", msg.bright_red()),
        },
    }
    configure_dir(name);
}
