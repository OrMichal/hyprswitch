use std::process;
use crate::{core::prelude::*};

pub fn kill_process(pid: PID) -> Result<(), AppError> {
        return process::Command::new("kill")
            .arg("-9")
            .arg(pid.clone().value().to_string())
            .output()
            .map_err(|_| AppError::KillProcessCannotKill(pid))
            .map(|_| { });
}

pub fn focus_process(pid: PID) -> Result<(), AppError> {
        let selector = format!("pid:{}", pid.clone().value());

        let lua = format!("hl.dsp.focus({{ window = \"{selector}\" }})");
        let attempts: [&[&str]; 2] = [&[lua.as_str()], &["focuswindow", selector.as_str()]];

        let mut reply = String::new();
        for args in attempts {
                let output = process::Command::new("hyprctl")
                        .arg("dispatch")
                        .args(args)
                        .output()
                        .map_err(|_| AppError::FocusInvalid(pid))?;

                reply = String::from_utf8_lossy(&output.stdout).trim().to_string();

                if reply == "ok" {
                        return Ok(());
                }
        }

        Err(AppError::FocusInvalid(pid))
}
