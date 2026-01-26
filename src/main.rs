
use fuser::{FileAttr, FileType, Filesystem, MountOption, ReplyAttr, ReplyData, ReplyDirectory, Request,};
use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::FileExt; // For read_at
use std::time::{Duration, UNIX_EPOCH};
use zerocopy::FromBytes;
use WizardFS::{BlockDevice, Inode, Superblock, BLOCK_SIZE, DirEntry};



const TTL: Duration = Duration::from_secs(1);

struct WizardFileSystem {
    disk: File,
    superblock: Superblock,
}

impl WizardFileSystem {
    fn get_inode(&mut self, ino: u64) -> Result<Inode, i32> {
        let inode_table_start = 2 * BLOCK_SIZE;
        let inode_size = std::mem::size_of::<Inode>() as u64;

        if ino == 0 { return Err(libc::ENOENT);}
        let offset = inode_table_start + ((ino - 1) * inode_size);

        let mut buffer = [0u8; std::mem::size_of::<Inode>()];
        self.disk.read_exact_at(&mut buffer, offset).map_err(|_| libc::EIO)?;

        Inode::read_from(&buffer[..]).ok_or(libc::EIO)
    }
}


    impl Filesystem for WizardFileSystem {
        fn getattr(&mut self, _req: &Request, ino: u64, _fh: Option<u64>, reply: ReplyAttr) {
            match self.get_inode(ino) {
                Ok(inode) => {
                    // Determine file type based on mode bits
                    // S_IFDIR is 0o040000 (16384). Check your mkfs constants!
                    let kind = if (inode.mode & 0o040000) != 0 {
                        FileType::Directory
                    } else {
                        FileType::RegularFile
                    };

                    let attr = FileAttr {
                        ino: inode.ino,
                        size: inode.size,
                        blocks: (inode.size + BLOCK_SIZE - 1) / BLOCK_SIZE,
                        atime: UNIX_EPOCH, // You can store real times in Inode later
                        mtime: UNIX_EPOCH,
                        ctime: UNIX_EPOCH,
                        crtime: UNIX_EPOCH,
                        kind,
                        perm: (inode.mode & 0o777) as u16,
                        nlink: inode.nlink as u32,
                        uid: inode.uid,
                        gid: inode.gid,
                        rdev: 0,
                        flags: 0,
                        blksize: BLOCK_SIZE as u32,
                    };
                    reply.attr(&TTL, &attr);
                }
                Err(error_code) => reply.error(error_code),
            }
        }
    }






fn main() {
    let mountpoint = std::env::args_os().nth(1).expect("Usage: cargo run --bin WizardFileSystem <mountpoint>");

    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open("Wfs_test.img")
        .expect("Failed to open disk image");

    let mut sb_buf = [0u8; 4096];
    file.read_exact_at(&mut sb_buf, 0).expect("Failed to read superblock");
    let sb = Superblock::read_from(&sb_buf[..]).expect("Invalid superblock");

    if sb.magic != 0x525553544653 {
        panic!("File system corrupted: Magic number mismatch!")
    }

    println!("Mounting Wfs");

    let fs = WizardFileSystem {disk: file, superblock: sb};
    let options = vec! [
        MountOption::RW,
        MountOption::FSName("wizardfs".to_string()),
        MountOption::AutoUnmount,
    ];

    fuser::mount2(fs, mountpoint, &options).unwrap();
}
