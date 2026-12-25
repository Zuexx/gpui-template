use std::io::BufRead as _;
use std::path::PathBuf;

fn main() {
    let home = PathBuf::from(std::env::var_os("APP_E2E_HOME").unwrap());
    let settings = std::fs::read_to_string(home.join("settings.json")).unwrap();
    eprintln!("started with {settings}");
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        if let Some(path) = line.strip_prefix("screenshot ") {
            let path = path.trim_matches('"').replace(r"\\", r"\");
            std::fs::write(path, "a picture").unwrap();
        }
        println!(r#"{{"ok":true,"elements":[]}}"#);
        if line == "quit" {
            return;
        }
    }
}
