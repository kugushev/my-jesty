use alloc::string::{FromUtf8Error, String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use pd::fs::error::ApiError;
use pd::fs::{FileOptions, FileOptionsExt, Fs};

pub fn open_file(path: &str) -> Option<Vec<u8>> {
    println!("Opening file: {}", path);
    let fs = Fs::Cached();
    let info = fs.metadata(&path).ok()?;
    let mut file = fs
        .open(&path, FileOptions::new().read(true).read_data(true))
        .ok()?;

    let mut buf = vec![0_u8; info.size as usize];
    let bytes = file.read(&mut buf, info.size).ok()?;

    println!("Read bytes {}", bytes);
    Some(buf)
}

pub fn open_text_file(path: &str) -> Option<String> {
    match open_file(path) {
        Some(bytes) => {
            let string = String::from_utf8(bytes);
            if string.is_err() {
                println!("Error reading file: {}", string.unwrap_err());
                return None;
            }
            Some(string.unwrap())
        }
        None => {
            println!("Can't open file {}", path);
            None
        }
    }
}
