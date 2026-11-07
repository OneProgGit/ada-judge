#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(clippy::nursery)]
#![deny(warnings)]
#![forbid(unsafe_code)]
#![allow(clippy::missing_errors_doc)]

use std::{env, process};

pub mod host;
pub mod map;

pub fn required_env(key: &str) -> String {
    match env::var(key) {
        Ok(value) => value,
        Err(error) => {
            tracing::error!(variable = key, %error, "required environment variable is missing");
            process::exit(1);
        }
    }
}
