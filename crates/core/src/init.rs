// this is a init command file the first module of this library
// it basically create a project structure for parley client and setup dir and files

use crate::{
    interface::Config,
    types::{ParleyError, ParleySuccess},
};
use std::fs;

// this is the main public function that just create the "parley-client" folder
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

// this is also a helper function which setup files and nested folders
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
