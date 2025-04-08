use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use pd::fs::error::ApiError;
use pd::fs::{FileOptions, FileOptionsExt, Fs};

pub fn open_file(path: &str) -> Result<Vec<u8>, ApiError> {
    let fs = Fs::Cached();
    let info = fs.metadata(&path)?;
    let mut file = fs.open(&path, FileOptions::new().read(true).read_data(true))?;

    let mut buf = vec![0_u8; info.size as usize];
    file.read(&mut buf, info.size)?;
    Ok(buf)
}

pub fn open_text_file(path: &str) -> Result<String, String> {
    match open_file(path) {
        Ok(bytes) => String::from_utf8(bytes).map_err(|e| e.to_string()),
        Err(err) => Err(err.to_string()),
    }
}
