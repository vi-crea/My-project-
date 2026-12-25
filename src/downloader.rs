use std::process::Command;

const FILTER_URL: &str =
    "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts";

pub fn download_filters() -> Result<(), String> {
    let output = Command::new("curl")
        .args(["-fLsS", FILTER_URL])
        .output()
        .map_err(|e| format!("Could not start curl: {e}"))?;

    if !output.status.success() {
        return Err("Filter download failed.".to_string());
    }

    std::fs::write("filters/default.txt", output.stdout)
        .map_err(|e| format!("Could not save filters: {e}"))?;

    println!("Filter list downloaded successfully.");
    Ok(())
}
