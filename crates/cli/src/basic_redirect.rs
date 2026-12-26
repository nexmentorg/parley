use owo_colors::OwoColorize;
use parley_api_core::{
    init::configure_dir,
    types::{InitErr, ParleyError},
};

pub fn init_parley(name: String, force: bool) {
    if let Err(err) = parley_api_core::init::init(force) {
        match err {
            ParleyError::InitError(init_err) => match init_err {
                InitErr::AlreadyInitialised => {
                    println!("{}", "Parley is already initialised.".bright_red())
                }
            },
        }
    }

    configure_dir(name);
}
