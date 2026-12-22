use crate::error::Error;
use crate::utils::headers::HeaderError;

pub fn bad_header(name: &str, error: HeaderError) -> Error {
    Error::bad_request(format!("{error} Nightbot {name} header"))
}
