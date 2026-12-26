use std::process::Command;
use std::{fs, io};

fn load_test_file(path: &std::path::Path) -> io::Result<String> {
    let content = fs::read_to_string(path)?;
    Ok(content)
}

pub fn run_test(path: &std::path::Path) -> io::Result<String> {
    let content = load_test_file(path)?;
    let mut results: Vec<String> = Vec::new();
    let lines = content.lines();

    for line in lines {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split('|').collect();

        let output = match Command::new(parts[0]).args(&parts[1..]).output() {
            Ok(output) => output,
            Err(error) => {
                results.push(format!("Execution error: {error}"));
                continue;
            }
        };

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        results.push(format!(
            "Command: {}\nStatus: {}\nstdout:\n{}\nstderr:\n{}",
            parts[0], output.status, stdout, stderr
        ));
    }

    Ok(results.join("\n\n"))
}
