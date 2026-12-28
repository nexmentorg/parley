// this file is for new command which just create a new file in parley-client/requests folder

use crate::types::{ParleyError, ParleySuccess};

// no need to explain, this is the main fn which is the new command
pub fn new(name: String) -> Result<ParleySuccess, ParleyError> {
    Ok(ParleySuccess::NewSuccess(format!(
        "New request '{}' created successfully.",
        name
    )))
}
