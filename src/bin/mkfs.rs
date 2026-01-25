use std::fs::{File};
use std::io::{Write, Seek, SeekFrom};
use zerocopy::IntoBytes;

use WizardFS::{
    Superblock,
    Inode,
    BLOCK_SIZE,
    DirEntry
};

const FS_SIZE: u64 = 10 * 1024 * 1024;
const INODE_COUNT: usize = 100;


fn main() -> std::io::Result<()> {
    let mut file = File::create("Wfs_test.img")?;
    file.set_len(FS_SIZE)?;

    let zero_block = [0u8; BLOCK_SIZE as usize];
    println!("Disk image created with size: {} bytes", FS_SIZE);

    let sb = Superblock {
        magic: 0xDEADBEEF,
        block_size: BLOCK_SIZE as u32,
        inode_count: INODE_COUNT as u32,
        free_blocks: (FS_SIZE / BLOCK_SIZE) as u32 - 10,
        unused: 0,
        _padding: [0; 4072]
    };
    file.seek(SeekFrom::Start(0))?;
    file.write_all(sb.as_bytes())?;

    println!("Superblock written to block 0.");

    let root_inode = Inode {
        ino: 1,
        mode: 0o40755,      // Directory (0o40000) + rwxr-xr-x (0o755)
        size: BLOCK_SIZE,   // It uses 1 block of data
        nlink: 2,           // '.' and '..'
        uid: 1000,
        gid: 1000,
        // Point to Block 6 for the directory data
        direct_pointers: {
            let mut ptrs = [0u64; 12];
            ptrs[0] = 6; // <--- IMPORTANT: The data lives at Block 6
            ptrs
        },
    };

    let inode_table_start = 2 * BLOCK_SIZE;
    file.seek(SeekFrom::Start(inode_table_start))?;

    file.write_all(&[0u8; std::mem::size_of::<Inode>()])?;
    file.write_all(root_inode.as_bytes())?;

    println!("Root Inode written");

    let mut root_data = Vec::with_capacity(BLOCK_SIZE as usize);
    let entry_self = DirEntry::new(1, ".");
    let entry_parent = DirEntry::new(1, ".."); // Parent of root is root

    root_data.extend_from_slice(entry_self.as_bytes());
    root_data.extend_from_slice(entry_parent.as_bytes());

    // Pad the rest of the block with zeros
    root_data.resize(BLOCK_SIZE as usize, 0);

    // Write to Block 6
    let data_block_start = 6 * BLOCK_SIZE;
    file.seek(SeekFrom::Start(data_block_start))?;
    file.write_all(&root_data)?;

    println!("Root directory data written to Block 6.");

    let mut bitmap = [0u8; BLOCK_SIZE as usize];
    bitmap[0] = 0xFE;

    let bitmap_start = 1* BLOCK_SIZE;
    file.seek(SeekFrom::Start(bitmap_start))?;
    file.write_all(&bitmap)?;

    println!("Block bitmap written.");
    Ok(())


}