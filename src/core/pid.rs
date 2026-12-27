use std::str::FromStr;

use crate::core::AppError;
use crate::types::{ParseError};

#[derive(Debug, Clone, Copy)]
pub struct PID(i32);

impl PID {
        pub fn new(num: i32) -> Result<PID, AppError> {
                if num < 0 {
                        return Err(AppError::InvalidPid);
                }

                Ok(PID(num))
        }

        pub fn value(&mut self) -> i32 {
                self.0.clone()
        }
}

impl core::fmt::Display for PID {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.0)
        }
}

impl FromStr for PID {
        type Err = ParseError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
                let val: i32 = s.parse().map_err(|_| ParseError::Int)?;
                let res = PID::new(val).map_err(|_| ParseError::InvalidInput)?;

                Ok(res)
        }
}
