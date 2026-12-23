use std::fs;

pub fn save_theme(theme_name: String) -> std::io::Result<()> {
    fs::write("projects/settings.conf", theme_name)
}

pub fn load_theme() -> Option<String> {
    fs::read_to_string("projects/settings.conf").ok()
}
