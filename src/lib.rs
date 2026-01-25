use std::fs::File;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};
use std::os::unix::fs::FileExt;

pub const BLOCK_SIZE: u64 = 4096;
#[repr(C)]
#[derive(IntoBytes, Immutable, KnownLayout, FromBytes)]
pub struct Superblock {
    pub magic: u64,
    pub block_size: u32,
    pub inode_count: u32,
    pub free_blocks: u32,
    pub unused: u32,
    pub _padding: [u8; 4072],
}

#[repr(C)]
#[derive(IntoBytes, Immutable, KnownLayout, FromBytes)]
pub struct Inode {
    pub ino: u64,
    pub size: u64,
    pub mode: u32, // Permissions and type (file vs dir)
    pub nlink: u32,
    pub uid: u32,
    pub gid: u32,
    pub direct_pointers: [u64; 12], // Direct links to data blocks
}

//"well thats the problem" ahh problem
#[repr(C)]
#[derive(IntoBytes, FromBytes, Immutable, KnownLayout, Debug, Clone, Copy)]
pub struct DirEntry {
    pub ino: u64,
    pub name_len: u8,
    pub name: [u8; 247], // Fills the struct to exactly 256 bytes
}

impl DirEntry {
    pub fn new(ino: u64, name_str: &str) -> Self {
        let mut name = [0u8; 247];
        let bytes = name_str.as_bytes();

        // Safety: truncate the name if it's longer than 247 bytes
        let copy_len = bytes.len().min(name.len());
        name[..copy_len].copy_from_slice(&bytes[..copy_len]);

        DirEntry {
            ino,
            name_len: copy_len as u8,
            name,
        }
    }
}

pub fn calc_blocks(size: u64) -> u64 {
    (size + BLOCK_SIZE - 1) / BLOCK_SIZE
}

pub struct BlockDevice {
    file: File,
    block_size: u32,
}

impl BlockDevice {
    pub fn read_block(&self, block_index: u64, buf: &mut [u8]) -> std::io::Result<()> {
        let offset = block_index * self.block_size as u64;
        self.file.read_exact_at(buf, offset)
    }

    pub fn write_block(&self, block_index: u64, buf: &[u8]) -> std::io::Result<()> {
        let offset = block_index * self.block_size as u64;
        self.file.write_all_at(buf, offset)
    }
}

