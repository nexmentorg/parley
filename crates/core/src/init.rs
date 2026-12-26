use crate::{
    interface::Config,
    types::{ParleyError, ParleySuccess},
};
use std::fs;

pub fn init(force: bool) -> Result<ParleySuccess, ParleyError> {
    let exists: bool =
        fs::exists("parley-client").expect("Unable to perform file system operations.");
    if exists && !force {
        Err(ParleyError::InitError(
            "Parley is already initialised.".into(),
        ))
    } else if exists && force {
        fs::remove_dir_all("parley-client").expect("Unable to perform file system operations.");
        fs::create_dir("parley-client").expect("Unable to perform file system operations");
        Ok(ParleySuccess::InitSuccess(
            "Parley initialised successfully.".into(),
        ))
    } else {
        fs::create_dir("parley-client").expect("Unable to perform file system operations.");
        Ok(ParleySuccess::InitSuccess(
            "Parley is initialised successfully.".into(),
        ))
    }
}

pub fn configure_dir(project_name: String) {
    let files = ["parley-client/parley.toml", "parley-client/.gitignore"];

    let folders = [
        "parley-client/requests/",
        "parley-client/collections/",
        "parley-client/flows/",
        "parley-client/.parley/",
    ];

    folders.iter().for_each(|folder| {
        fs::create_dir_all(folder).expect("Unable to create folder.");
    });

    files.iter().for_each(|file| {
        fs::File::create(file).expect("Unable to create file.");
    });

    fs::write("parley-client/.gitignore", ".parley/").expect("Unable to write to a file.");

    let config = Config { name: project_name };

    let file_content = toml::to_string_pretty(&config).unwrap();

    fs::write("parley-client/parley.toml", file_content).expect("Unable to write to files.");
}
