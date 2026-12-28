// this file determine every types used in this library
// its similar how we do in typescript, so i copy it from there

use crate::interface::InspectResponse;

// this is a silly error type
// i am kinda intermediate rust dev so this was very easy to implement
pub enum ParleyError {
    InitError(String),    // error type for init comment
    InspectError(String), // error type for inspect command
    NewError(String),     // error type ( oh you got that now ), its for new command
}

// no comment on this this is same as the ParleyError type
pub enum ParleySuccess {
    InitSuccess(String),             // success type for init command
    InspectSuccess(InspectResponse), // it returns a response instead of a string
    NewSuccess(String),              // success type for new command
}
