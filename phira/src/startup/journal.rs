use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const CURRENT: &str = "Phichous-startup-log.txt";
const PREVIOUS: &str = "Phichous-startup-previous.txt";
const LIMIT: u64 = 64 * 1024;

pub(super) fn prepare(directory: &Path, identity: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(directory)?;
    let path = directory.join(CURRENT);
    match fs::File::open(&path) {
        Ok(previous_file) => {
            let mut previous = Vec::new();
            previous_file.take(LIMIT).read_to_end(&mut previous)?;
            fs::write(directory.join(PREVIOUS), previous)?;
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::write(&path, format!("{identity}\n"))?;
    Ok(path)
}

pub(super) fn append(path: &Path, message: &str) -> io::Result<()> {
    let mut file = fs::OpenOptions::new().append(true).open(path)?;
    let remaining = LIMIT.saturating_sub(file.metadata()?.len()) as usize;
    if remaining <= 1 {
        return Ok(());
    }
    let mut end = message.len().min(remaining - 1);
    while !message.is_char_boundary(end) {
        end -= 1;
    }
    file.write_all(message[..end].as_bytes())?;
    file.write_all(b"\n")?;
    file.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_preserves_last_boot_and_does_not_replace_other_documents() {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("Documents");
        let path = prepare(&directory, "build 75 first").unwrap();
        fs::write(directory.join("my-file.txt"), "keep").unwrap();
        fs::write(directory.join("Phichous-startup-error.txt"), "older error").unwrap();
        append(&path, "Stage: graphics bootstrap").unwrap();
        let first = fs::read(&path).unwrap();
        prepare(&directory, "build 75 second").unwrap();
        assert_eq!(fs::read(directory.join(PREVIOUS)).unwrap(), first);
        assert_eq!(fs::read_to_string(&path).unwrap(), "build 75 second\n");
        assert_eq!(fs::read_to_string(directory.join("my-file.txt")).unwrap(), "keep");
        assert_eq!(fs::read_to_string(directory.join("Phichous-startup-error.txt")).unwrap(), "older error");
    }
    #[test]
    fn log_is_bounded_and_keeps_valid_utf8() {
        let root = tempfile::tempdir().unwrap();
        let path = prepare(root.path(), "header").unwrap();
        append(&path, &"阶段".repeat(LIMIT as usize)).unwrap();
        append(&path, "must not exceed cap").unwrap();
        let bytes = fs::read(path).unwrap();
        assert!(bytes.len() <= LIMIT as usize);
        assert!(std::str::from_utf8(&bytes).is_ok());
    }
}
