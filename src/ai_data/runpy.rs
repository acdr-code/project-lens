use std::env::consts::OS;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn get_venv_path() -> String {
    match OS {
        "windows" => ".venv/Scripts/python.exe".to_string(),
        "linux" | "macos" => ".venv/bin/python".to_string(),
        _ => panic!("Unknown OS"),
    }
}

pub fn run_python(api: &str, project_name: &str) -> Result<String, String> {
    let venv_path = get_venv_path();

    if !Path::new(&venv_path).exists() {
        return Err("Python virtual environment not found. Please create .venv first.".to_string());
    }

    let mut child = Command::new(&venv_path)
        .arg("ai_analyze/main.py")
        .arg("--name")
        .arg(project_name)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start Python: {e}"))?; //debug mode

    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "{api}").map_err(|e| e.to_string())?;
    }

    let output = child.wait_with_output().map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string()) //debug mode
    }
}
