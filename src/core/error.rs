use crate::core::{PID};

#[derive(Debug)]
pub enum AppError {
        KillProcessCannotKill(PID),
        FocusInvalid(PID),
        InvalidPid,
        InvalidOperation,
        CannotGetProcesses
}

impl core::fmt::Display for AppError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let msg = match self {
                        AppError::InvalidOperation => "Invalid operation detected".to_string(),
                        AppError::InvalidPid => "Invalid PID passed".to_string(),
                        AppError::FocusInvalid(pid) => format!("Cannot focus invalid process: {}", pid),
                        AppError::KillProcessCannotKill(pid) => format!("Cannot kill process: {}", pid),
                        AppError::CannotGetProcesses => "Cannot get processes".to_string()
                };

                write!(f, "{}", msg)
        }
}
