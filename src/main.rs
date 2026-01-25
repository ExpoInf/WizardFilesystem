
use fuser::{Filesystem, ReplyAttr, Request};
use std::time::{Duration, UNIX_EPOCH};
use WizardFS::BlockDevice;

struct Wfs {
    device: BlockDevice,
}
impl Filesystem for Wfs {
    fn getattr(&mut self, _req: &Request, ino: u64, fh: Option<u64>, reply: ReplyAttr) {
        // 1. Read the Inode from disk using your BlockDevice
        // 2. Convert your Inode struct into fuser::FileAttr
        let attr = fuser::FileAttr {
            ino,
            size: 1024, // simplified
            blocks: 1,
            atime: UNIX_EPOCH,
            mtime: UNIX_EPOCH,
            ctime: UNIX_EPOCH,
            crtime: UNIX_EPOCH,
            kind: fuser::FileType::RegularFile,
            perm: 0o644,
            nlink: 1,
            uid: 501,
            gid: 20,
            rdev: 0,
            flags: 0,
            blksize: 4096,
        };

        reply.attr(&Duration::new(1, 0), &attr);
    }
}






fn main() {

}
