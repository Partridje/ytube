use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::io;
use std::path::Path;

/// Load JSON from `path`. Returns `T::default()` if the file does not exist.
pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> io::Result<T> {
    match fs::read(path) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e),
    }
}

/// Write `value` as pretty JSON to `path`, creating parent dirs as needed.
pub fn save_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec_pretty(value)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_returns_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nope.json");
        let got: Vec<u32> = load_json(&path).unwrap();
        assert_eq!(got, Vec::<u32>::new());
    }

    #[test]
    fn round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/data.json");
        save_json(&path, &vec![1u32, 2, 3]).unwrap();
        let got: Vec<u32> = load_json(&path).unwrap();
        assert_eq!(got, vec![1, 2, 3]);
    }
}
