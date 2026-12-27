use crate::interface::InspectResponse;

pub enum ParleyError {
    InitError(String),
    InspectError(String),
}

pub enum ParleySuccess {
    InitSuccess(String),
    InspectSuccess(InspectResponse),
}
