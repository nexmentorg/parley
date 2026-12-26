pub enum ParleyError {
    InitError(InitErr),
}

pub enum InitErr {
    AlreadyInitialised,
}

pub enum ParleySuccess {
    InitSuccess(InitOk),
}

pub enum InitOk {
    Initialised,
}
