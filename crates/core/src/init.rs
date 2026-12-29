// this is init command file, the first module of this library
// it basically create a project structure for parley client and setup directories and files

use crate::{
    interface::{Config, ConfigConfig, ConfigProject},
    types::{ParleyError, ParleySuccess},
};
use std::fs;

// this function creates the "parley-client" folder
pub fn create_parent_folder(force: bool) -> Result<ParleySuccess, ParleyError> {
    let exists = match fs::exists("parley-client") {
        Ok(exist) => exist,
        Err(_e) => {
            return Err(ParleyError::FileIo(
                "Unable to check if a folder exists or not.".into(),
            ));
        }
    };

    if exists && !force {
        Err(ParleyError::InitError(
            "Parley is already initialised.".into(),
        ))
    } else if exists && force {
        fs::remove_dir_all("parley-client")
            .map_err(|_e| ParleyError::FileIo("Unable to remove 'parley-client' folder.".into()))?;
        fs::create_dir("parley-client")
            .map_err(|_e| ParleyError::FileIo("Unable to create 'parley-client' folder".into()))?;
        Ok(ParleySuccess::InitSuccess(
            "SUCCESS: removed previous 'parley client'.\nSUCCESS: 'parley-client' folder created successfully."
                .into(),
        ))
    } else {
        fs::create_dir("parley-client")
            .map_err(|_e| ParleyError::FileIo("Unable to create 'parley-client' folder.".into()))?;
        Ok(ParleySuccess::InitSuccess(
            "SUCCESS: 'parley-client' folder created successfully.".into(),
        ))
    }
}

// this function setup files and nested folders
pub fn configure_dir(project_name: String) -> Result<ParleySuccess, ParleyError> {
    let files = [
        "parley-client/parley.toml",
        "parley-client/.gitignore",
        "parley-client/.parley/env.toml",
        "parley-client/.parley/.env",
    ];

    let folders = [
        "parley-client/requests/",
        "parley-client/collections/",
        "parley-client/assets/",
        "parley-client/.parley/",
    ];

    folders.iter().for_each(|folder| {
        let _ = fs::create_dir_all(folder).map_err(|err| {
            ParleyError::FileIo(format!(
                "Unable to create {} folder due to err: {}",
                folder, err
            ))
        });
    });

    files.iter().for_each(|file| {
        let _ = fs::File::create(file).map_err(|err| {
            ParleyError::FileIo(format!(
                "Unable to create {} file due to err: {}",
                file, err
            ))
        });
    });

    fs::write(
        "parley-client/.gitignore",
        ".parley/.env*\n!.parley/env.example",
    )
    .map_err(|_e| ParleyError::FileIo("Unable to write 'parley-client/.gitignore' file.".into()))?;

    fs::write(
        "parley-client/.parley/env.toml",
        "# this file will be committed to git to please don't keep any secrets here",
    )
    .map_err(|_e| {
        ParleyError::FileIo("Unable to write '.parley-client/.parley/env.toml' file.".into())
    })?;

    fs::write("parley-client/.parley/.env", "# this file is to store secrets, define them here as usual env file\n# to use them in other file use '{{env.var_name}}' in other files").map_err(|_e| ParleyError::FileIo("Unable to write 'parley-client/.parley/.env' file.".into()))?;

    let config = Config {
        project: ConfigProject {
            name: project_name,
            version: "1".to_string(),
        },
        config: ConfigConfig {
            default_env: "dev".to_string(),
            timeout: 30000,
            redirects: false,
        },
    };

    let file_content = toml::to_string(&config)
        .map_err(|e| ParleyError::TomlParsing(format!("Unable to serialize config: {e}")))?;

    fs::write("parley-client/parley.toml", file_content).map_err(|e| {
        ParleyError::FileIo(format!("Unable to write 'parley-client/parley.toml': {e}"))
    })?;

    Ok(ParleySuccess::InitSuccess(
        "SUCCESS: directories and files configured successfully.".into(),
    ))
}
