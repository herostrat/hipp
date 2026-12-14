use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;
use std::thread;
use std::time::Duration;

const I2C_SLAVE: libc::Ioctl = 0x0703;
const I2C_FUNCS: libc::Ioctl = 0x0705;
const I2C_RDWR: libc::Ioctl = 0x0707;
const DDC_ADDRESS: u16 = 0x37;

pub(super) struct I2cAdapter {
    file: File,
    method: I2cMethod,
    delay: Duration,
}

#[derive(Clone, Copy, Debug)]
pub enum I2cMethod {
    File,
    Rdwr,
}

impl I2cAdapter {
    pub(super) fn open(
        path: &Path,
        method: I2cMethod,
        delay: Duration,
        verify_target: impl FnOnce() -> Result<(), String>,
    ) -> Result<Self, String> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|error| {
                let hint = match error.kind() {
                    io::ErrorKind::NotFound => " (check i2c-dev and the DRM adapter)",
                    io::ErrorKind::PermissionDenied => {
                        " (check the device's ACL / udev permissions)"
                    }
                    _ => "",
                };
                format!("{}: {error}{hint}", path.display())
            })?;
        if !file
            .metadata()
            .map_err(|error| error.to_string())?
            .file_type()
            .is_char_device()
        {
            return Err(format!("{} is not a character device", path.display()));
        }
        let fd = file.as_raw_fd();
        // SAFETY: fd belongs to the open device and the flags take no extra arguments.
        if unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) } < 0 {
            let error = io::Error::last_os_error();
            return Err(format!(
                "{}: cannot lock I²C adapter (another client may hold it): {error}",
                path.display()
            ));
        }
        verify_target()?;
        let mut functions: libc::c_ulong = 0;
        // SAFETY: Linux I2C_FUNCS takes a pointer to an unsigned long for the adapter mask.
        if unsafe { libc::ioctl(fd, I2C_FUNCS, &mut functions as *mut libc::c_ulong) } < 0 {
            return Err(format!(
                "{}: I2C_FUNCS: {}",
                path.display(),
                io::Error::last_os_error()
            ));
        }
        if functions & 1 == 0 {
            return Err(format!(
                "{}: adapter does not support raw I²C transfers",
                path.display()
            ));
        }
        // SAFETY: I2C_SLAVE takes the 7-bit address by value. It also checks for kernel drivers
        // already using the address, even when subsequent transfers use the I2C_RDWR path.
        if unsafe { libc::ioctl(fd, I2C_SLAVE, libc::c_ulong::from(DDC_ADDRESS)) } < 0 {
            return Err(format!(
                "{}: I2C_SLAVE 0x37: {}",
                path.display(),
                io::Error::last_os_error()
            ));
        }
        Ok(Self {
            file,
            method,
            delay,
        })
    }

    pub(super) fn exchange(&mut self, frame: &mut [u8], reply: &mut [u8]) -> Result<usize, String> {
        let sent = match self.method {
            I2cMethod::File => self.file.write(frame),
            I2cMethod::Rdwr => rdwr(&self.file, frame, false),
        }
        .map_err(|error| format!("sending DDC/CI read request: {error}"))?;
        if sent != frame.len() {
            return Err(format!(
                "short I²C request: sent {sent} of {} bytes",
                frame.len()
            ));
        }
        // One transfer and STOP before waiting, then a separate read transfer.
        thread::sleep(self.delay);
        match self.method {
            I2cMethod::File => self.file.read(reply),
            I2cMethod::Rdwr => rdwr(&self.file, reply, true),
        }
        .map_err(|error| format!("reading DDC/CI reply: {error}"))
    }
}

#[repr(C)]
struct I2cMessage {
    addr: u16,
    flags: u16,
    len: u16,
    buf: *mut u8,
}

#[repr(C)]
struct I2cTransfer {
    msgs: *mut I2cMessage,
    nmsgs: u32,
}

fn rdwr(file: &File, buffer: &mut [u8], read: bool) -> io::Result<usize> {
    let mut message = I2cMessage {
        addr: DDC_ADDRESS,
        flags: u16::from(read), // I2C_M_RD = 1
        len: buffer.len() as u16,
        buf: buffer.as_mut_ptr(),
    };
    let mut transfer = I2cTransfer {
        msgs: &mut message,
        nmsgs: 1,
    };
    // SAFETY: Linux i2c-dev ABI structs above are repr(C). Both structs and buffer remain
    // valid until the synchronous ioctl returns; only one I2C message is submitted.
    match unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            I2C_RDWR,
            &mut transfer as *mut I2cTransfer,
        )
    } {
        1 => Ok(buffer.len()),
        0 => Err(io::Error::other("no I²C message was transferred")),
        _ => Err(io::Error::last_os_error()),
    }
}
