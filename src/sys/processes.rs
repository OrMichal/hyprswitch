use crate::core::{AppError, Process};
use std::process;

pub fn get_running_processes(query: &str) -> Result<Vec<Process>, AppError> {
    let output = process::Command::new("ps")
        .args(["-A", "-o", "pid=,comm="])
        .stdout(process::Stdio::piped())
        .output()
        .map_err(|_| AppError::CannotGetProcesses)?;

    if !output.status.success() {
        return Err(AppError::CannotGetProcesses);
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|_| AppError::CannotGetProcesses)?;


    let processes = stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|l| l.trim_start())
        .map(|l| l.parse::<Process>())
        .flatten()
        .filter(|p| p.name.contains(query))
        .collect();

    Ok(processes)
}
