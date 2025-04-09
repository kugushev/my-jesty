use alloc::string::{FromUtf8Error, String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use pd::fs::error::ApiError;
use pd::fs::{FileOptions, FileOptionsExt, Fs};

pub fn open_file(path: &str) -> Result<Vec<u8>, ApiError> {
    println!("Opening file: {}", path);
    let fs = Fs::Cached();
    let info = fs.metadata(&path)?;
    let mut file = fs.open(&path, FileOptions::new().read(true).read_data(true))?;

    let mut buf = vec![0_u8; info.size as usize];
    let bytes = file.read(&mut buf, info.size)?;

    println!("Read bytes {}", bytes);
    Ok(buf)
}

pub fn open_text_file(path: &str) -> Option<String> {
    match open_file(path) {
        Ok(bytes) => {
            let string = String::from_utf8(bytes);
            match string {
                Ok(string) => Some(string),
                Err(err) => {
                    println!("Error reading file: {}", err);
                    None
                }
            }
        }
        Err(err) => {
            println!("Error opening file {err}");
            None
        }
    }
}
