use anyhow::{Context, Result};
use std::fs::File;
use std::os::unix::io::AsRawFd;

const BLOCK_SIZE: u64 = 4096;

pub fn punch_hole(file: &File, offset: u64, len: u64) -> Result<u64> {
    let aligned_start = (offset + BLOCK_SIZE - 1) & !(BLOCK_SIZE - 1);
    let aligned_end = (offset.saturating_add(len)) & !(BLOCK_SIZE - 1);

    if aligned_end <= aligned_start {
        return Ok(0);
    }

    let aligned_len = aligned_end - aligned_start;

    #[cfg(target_os = "linux")]
    {
        let fd = file.as_raw_fd();
        let mode = libc::FALLOC_FL_PUNCH_HOLE | libc::FALLOC_FL_KEEP_SIZE;
        let ret = unsafe {
            libc::fallocate64(
                fd,
                mode,
                aligned_start as libc::off64_t,
                aligned_len as libc::off64_t,
            )
        };
        if ret != 0 {
            let err = std::io::Error::last_os_error();
            return Err(err).context("fallocate(FALLOC_FL_PUNCH_HOLE) failed");
        }
        Ok(aligned_len)
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = (file, aligned_start, aligned_len);
        anyhow::bail!("fallocate hole punching is only supported on Linux");
    }
}
