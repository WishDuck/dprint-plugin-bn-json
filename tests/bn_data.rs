//! Formats every `.json` file in the Cataclysm-BN `data` directory at `$BN_DATA` and checks that no byte
//! changes. Cataclysm-BN keeps its data formatted with json_formatter, so a changed byte means the plugin
//! and json_formatter differ. `data/names` is skipped, like in `build-scripts/format-json.sh`.
//! CI runs this test on the data of a fixed Cataclysm-BN release.

use std::path::{Path, PathBuf};

fn json_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            json_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "json") {
            files.push(path);
        }
    }
}

#[test]
#[ignore = "needs BN_DATA, the path to the data directory of a Cataclysm-BN checkout"]
fn formats_bn_data_without_changes() {
    let data = PathBuf::from(std::env::var("BN_DATA").expect("BN_DATA is not set"));
    let mut files = Vec::new();
    json_files(&data, &mut files);
    files.retain(|path| !path.starts_with(data.join("names")));
    assert!(!files.is_empty(), "no .json files in {}", data.display());

    let changed: Vec<String> = files
        .iter()
        .filter_map(|path| {
            let text = std::fs::read(path).unwrap();
            match dprint_plugin_bn_json::format_bytes(&text) {
                Ok(formatted) if formatted == text => None,
                Ok(_) => Some(format!("{}: changed", path.display())),
                Err(error) => Some(format!("{}: {error}", path.display())),
            }
        })
        .collect();
    assert!(
        changed.is_empty(),
        "{} of {} files:\n{}",
        changed.len(),
        files.len(),
        changed.join("\n")
    );
    println!("{} files unchanged", files.len());
}
