use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::PathBuf,
};

const VAULT_PATH: &str = "./lokiDB/";

pub struct StorageManager {
    counter: u32,
    current_idx: u32,
}

impl StorageManager {
    pub fn new() -> Self {
        return StorageManager {
            current_idx: 0,
            counter: 0,
        };
    }

    pub fn flush_page(
        &mut self,
        buffered_page: [u8; 4096],
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.counter == 4 {
            self.current_idx += 1;
            self.counter = 0;
        }

        let idx = self.current_idx;
        let file_name = format!("{VAULT_PATH}file{idx}");
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(file_name)?;
        file.write_all(&buffered_page)?;
        self.counter += 1;
        Ok(())
    }

    pub fn list_files(&self) -> io::Result<impl Iterator<Item = PathBuf>> {
        let entries = fs::read_dir(VAULT_PATH)?;

        let files = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().map(|ft| ft.is_file()).unwrap_or(false))
            .map(|entry| entry.path());

        Ok(files)
    }
}
