use crate::interface::InspectResponse;

// error type for parley
pub enum ParleyError {
    InitError(String),    // error type for init command
    FileIo(String),       // error type for fs operations
    InspectError(String), // error type for inspect command
    NewError(String),     // error type for new command
    TomlParsing(String),  // error type for parsing struct to toml or toml to struct
}

// success type for parlet
pub enum ParleySuccess {
    InitSuccess(String),             // success type for init command
    InspectSuccess(InspectResponse), // success type for inspect command and it returns a response
    NewSuccess(String),              // success type for new command
}
