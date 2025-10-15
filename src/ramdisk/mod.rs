use alloc::{boxed::Box, collections::btree_map::BTreeMap, string::{String, ToString}, sync::Arc, vec::{self, Vec}};
use spin::Mutex;
use crate::FileType;

use super::prelude::*;

static DEFAULT_NAME: &str = "RAMDISK";

pub struct RAMDisk {
    name: Option<String>,
    tree: BTreeMap<String, FileRef>,
    capacity: Option<usize>,
    size: usize,
    read_only: bool
}

impl RAMDisk {
    pub fn new_empty(name: Option<String>, max_capacity: Option<usize>, read_only: bool) -> Self {
        Self {
            tree: BTreeMap::new(),
            capacity: max_capacity,
            size: 0,
            read_only,
            name
        }
    }

    pub fn zero_out(&mut self) {
        self.tree.clear();
    }

    fn memory_used(&self) -> usize {
        self.size
    }
}

impl File for RAMDisk {
    fn get_type(&self) -> VFSResult<FileType> {
        Ok(FileType::Directory)
    }

    fn get_size(&self) -> VFSResult<usize> {
        Ok(self.tree.len())
    }

    fn get_name(&self) -> VFSResult<&str> {
        match &self.name {
            Some(name) => Ok(name),
            None => Ok(DEFAULT_NAME)
        }
    }

    fn list(&self) -> VFSResult<Vec<FileRef>> {
        let entries = self.tree
            .iter()
            .map(|(name, file)| file.clone())
            .collect();
        Ok(entries)
    }

    fn create_dir(&mut self, name: &str) -> VFSResult<FileRef> {
        let dir = Directory::new(name);
        let file_obj: FileRef = FileRef::new(Box::new(dir));
        self.tree.insert(name.to_string(), file_obj);
        let entry = self.tree.get(name).unwrap();
        Ok(entry.clone())
    }
}

struct Directory {
    name: String,
    tree: BTreeMap<String, FileRef>,
    size: usize
}

impl Directory {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            tree: BTreeMap::new(),
            size: 0
        }
    }
}

impl File for Directory {
    fn get_type(&self) -> VFSResult<FileType> {
        Ok(FileType::Directory)
    }

    fn get_size(&self) -> VFSResult<usize> {
        Ok(self.tree.len())
    }

    fn get_name(&self) -> VFSResult<&str> {
        Ok(&self.name)
    }

    fn list(&self) -> VFSResult<Vec<FileRef>> {
        let entries = self.tree
            .iter()
            .map(|(name, file)| file.clone())
            .collect();
        Ok(entries)
    }
}