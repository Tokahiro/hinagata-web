use std::io;

use app::{ConfigError, OpenError};
use application::Error;

/// An error with its exit code. The help text lists the codes.
pub(crate) struct Failure {
    pub(crate) code: u8,
    pub(crate) message: String,
}

const BROKEN: u8 = 1;
const INVALID: u8 = 2;
const NOT_FOUND: u8 = 3;
const TAKEN: u8 = 4;

impl Failure {
    pub(crate) fn no_person_named(name: &str) -> Self {
        Self {
            code: NOT_FOUND,
            message: format!("there is no person with the name {name}"),
        }
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        let code = match error {
            Error::Invalid(_) => INVALID,
            Error::PersonNotFound(_) | Error::ExpenseNotFound(_) => NOT_FOUND,
            Error::NameTaken(_) | Error::Conflict => TAKEN,
            Error::Store(_) => BROKEN,
        };
        Self {
            code,
            message: error.to_string(),
        }
    }
}

impl From<ConfigError> for Failure {
    fn from(error: ConfigError) -> Self {
        Self {
            code: BROKEN,
            message: error.to_string(),
        }
    }
}

impl From<OpenError> for Failure {
    fn from(error: OpenError) -> Self {
        Self {
            code: BROKEN,
            message: error.to_string(),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self {
            code: BROKEN,
            message: error.to_string(),
        }
    }
}
