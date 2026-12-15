pub fn write_config(write_content: &str, project_name: &str) -> std::io::Result<()> {
    std::fs::write(project_name, write_content)
}