use std::{
    fs::File,
    io::{self, BufReader, Read},
    path::PathBuf,
};

use crate::storage_manager::{self, StorageManager};
use bincode::{Decode, Encode, config};

const PAGE_SIZE: usize = 4096; // 4K 
const FILE_SIZE: usize = PAGE_SIZE * 4;
const HEADER_SIZE: usize = 8;
const DATA_SIZE: usize = PAGE_SIZE - HEADER_SIZE;
const PAGE_MAGIC: &[u8; 4] = b"PAGE";

#[derive(Encode, Debug, Clone, Decode)]
pub struct Tuple {
    pub key: u64,
    pub value: u64,
}

#[derive(Encode, Debug, Clone, Decode)]
struct Page {
    entries: Vec<Tuple>,
}

pub struct Pager {
    current_page: Page,
    storage_manager: StorageManager,
}

impl Drop for Pager {
    fn drop(&mut self) {
        let buffer = self.to_bytes().unwrap();
        self.storage_manager.flush_page(buffer);
    }
}
impl Pager {
    pub fn new() -> Pager {
        Pager {
            current_page: Page {
                entries: Vec::new(),
            },
            storage_manager: StorageManager::new(),
        }
    }

    pub fn add_entry(&mut self, entry: Tuple) -> Result<(), Box<dyn std::error::Error>> {
        let mut candidates = self.current_page.entries.clone();
        candidates.push(entry);

        let encoded = bincode::encode_to_vec(&candidates, bincode::config::standard())?;

        if encoded.len() > DATA_SIZE {
            let buffer = self.to_bytes()?;
            self.storage_manager.flush_page(buffer)?;
            self.current_page = Page {
                entries: vec![candidates.pop().unwrap()],
            };
        } else {
            self.current_page.entries = candidates;
        }
        Ok(())
    }

    fn to_bytes(&self) -> Result<[u8; PAGE_SIZE], Box<dyn std::error::Error>> {
        let encoded =
            bincode::encode_to_vec(&self.current_page.entries, bincode::config::standard())?;

        if encoded.len() > DATA_SIZE {
            return Err(io::Error::other("Capacity is full").into());
        }

        let mut buffer = [0u8; PAGE_SIZE];

        buffer[0..4].copy_from_slice(PAGE_MAGIC);

        let payload_len = encoded.len() as u32;

        buffer[4..8].copy_from_slice(&payload_len.to_le_bytes());

        buffer[HEADER_SIZE..HEADER_SIZE + encoded.len()].copy_from_slice(&encoded);

        Ok(buffer)
    }
    pub fn get_value(&self, key: u64) -> Option<u64> {
        for file in self.storage_manager.list_files().unwrap() {
            let pages = self.get_pages_from_file(file).unwrap();
            for page in pages {
                for entry in page.entries {
                    println!("Checking key... {}", entry.key);
                    if entry.key == key {
                        return Some(entry.value);
                    }
                }
            }
        }
        return None;
    }
    fn get_pages_from_file(&self, path: PathBuf) -> Result<Vec<Page>, Box<dyn std::error::Error>> {
        let mut file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);

        let mut pages: Vec<Page> = Vec::new();

        let mut buffer = [0u8; PAGE_SIZE];
        loop {
            let bytes_read = reader.read(&mut buffer)?;

            if bytes_read == 0 {
                break;
            }

            // let encoded =
            // bincode::encode_to_vec(&self.current_page.entries, bincode::config::standard())?;
            let (decoded_page, page_bytes): (Page, usize) =
                bincode::decode_from_slice(&buffer, config::standard())?;

            pages.push(decoded_page);
        }
        Ok(pages)
    }
}
