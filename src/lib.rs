/*
 * Copyright 2025 Oxide Computer Company
 */

use std::{
    ffi::{CStr, c_void},
    os::fd::{AsRawFd, RawFd},
    path::Path,
};

use anyhow::{Result, anyhow, bail};
use libc::ioctl;

pub mod sys;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Graphics,
    Text,
    ResetText,
}

#[derive(Debug, Clone, Copy)]
pub enum PixelLayout {
    /**
     * Four bytes per pixel: blue, green, red, and unused.
     */
    Bgr32,
}

impl PixelLayout {
    fn new(info: &sys::gfxfb_info) -> Result<Self> {
        let msr = info.red_mask_size;
        let msg = info.green_mask_size;
        let msb = info.blue_mask_size;
        if msr != 8 || msg != 8 || msb != 8 {
            bail!("unsupported pixel mask size: r {msr} g {msg} b {msg}");
        }

        Ok(
            match (
                info.red_field_position,
                info.green_field_position,
                info.blue_field_position,
            ) {
                (16, 8, 0) => Self::Bgr32,
                (r, g, b) => {
                    bail!("unsupported pixel layout: r {r} g {g} b {b}")
                }
            },
        )
    }

    pub fn rgb_to_pix(&self, r: u8, g: u8, b: u8) -> u32 {
        match self {
            PixelLayout::Bgr32 => {
                (r as u32) << 16 | (g as u32) << 8 | (b as u32)
            }
        }
    }
}

#[derive(Debug)]
pub struct Attr {
    attr: sys::fbgattr,
}

impl Attr {
    pub fn info(&self) -> &sys::gfxfb_info {
        let info =
            self.attr.sattr.dev_specific.as_ptr() as *const sys::gfxfb_info;

        unsafe { info.as_ref().unwrap() }
    }
}

pub struct Framebuffer {
    f: std::fs::File,
    id: String,
    buf: *mut c_void,
    buf_size: usize,
    h: u32,
    w: u32,
    pitch: u32,
    pixl: PixelLayout,
}

impl Framebuffer {
    pub fn open_default() -> Result<Self> {
        Self::open("/dev/fb")
    }

    pub fn open<P: AsRef<Path>>(dev: P) -> Result<Self> {
        let p = dev.as_ref();

        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(p)
            .map_err(|e| anyhow!("could not open {p:?}: {e}"))?;
        let fd = f.as_raw_fd();

        let mut vid: sys::vis_identifier = unsafe { std::mem::zeroed() };
        let r = unsafe { ioctl(fd, sys::VIS_GETIDENTIFIER, &mut vid) };
        if r < 0 {
            let e = std::io::Error::last_os_error();

            bail!("VIS_GETIDENTIFIER failed: {e}");
        }

        let id = match CStr::from_bytes_until_nul(vid.name.as_slice()) {
            Ok(cs) => match cs.to_str() {
                Ok(s) => s.to_string(),
                Err(e) => bail!("bad identifier: {e}"),
            },
            Err(e) => {
                bail!("bad identifier: {e}");
            }
        };

        /*
         * Make sure we understand the format of the device-specific attributes
         * object:
         */
        if id != "illumos_fb" {
            bail!("unhandled framebuffer id: {id:?}");
        }

        let a = attr(fd)?;
        let i = a.info();

        let bpp = a.attr.fbtype.fb_depth;
        if bpp != 32 {
            bail!("only 32-bit colour is supported, not {bpp}-bit");
        }

        let pixl = PixelLayout::new(i)?;

        /*
         * Map the framebuffer into process memory so that we can draw to it.
         */
        let buf_size: usize = a.attr.fbtype.fb_size.try_into().unwrap();
        let buf = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                buf_size,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd,
                0,
            )
        };
        if buf.is_null() {
            let e = std::io::Error::last_os_error();

            bail!("could not map the framebuffer: {e}");
        }

        Ok(Self {
            id,
            f,
            buf,
            buf_size,
            h: a.attr.fbtype.fb_height.try_into().unwrap(),
            w: a.attr.fbtype.fb_width.try_into().unwrap(),
            pitch: i.pitch,
            pixl,
        })
    }

    pub fn id(&self) -> &str {
        self.id.as_str()
    }

    pub fn height(&self) -> u32 {
        self.h
    }

    pub fn width(&self) -> u32 {
        self.w
    }

    pub fn mode(&self) -> Result<Mode> {
        let fd = self.f.as_raw_fd();
        let mut mode = sys::KD_TEXT;

        if unsafe { ioctl(fd, sys::KDGETMODE, &mut mode) } < 0 {
            let e = std::io::Error::last_os_error();

            bail!("KDGETMODE failed: {e}");
        }

        Ok(match mode {
            sys::KD_TEXT => Mode::Text,
            sys::KD_GRAPHICS => Mode::Graphics,
            sys::KD_RESETTEXT => Mode::ResetText,
            other => bail!("KDGETMODE: invalid mode {other:}"),
        })
    }

    pub fn mode_set(&self, mode: Mode) -> Result<()> {
        let fd = self.f.as_raw_fd();
        let mode = match mode {
            Mode::Text => sys::KD_TEXT,
            Mode::Graphics => sys::KD_GRAPHICS,
            Mode::ResetText => sys::KD_RESETTEXT,
        };

        if unsafe { ioctl(fd, sys::KDSETMODE, mode) } < 0 {
            let e = std::io::Error::last_os_error();

            bail!("KDSETMODE failed: {e}");
        }

        Ok(())
    }

    pub fn attr(&self) -> Result<Attr> {
        attr(self.f.as_raw_fd())
    }

    pub fn clear(&self) {
        for y in 0..self.h {
            for x in 0..self.w {
                let offset = (4 * x + y * self.pitch) as usize;
                let pixp = unsafe { self.buf.add(offset) } as *mut u32;

                unsafe { std::ptr::write_volatile(pixp, 0u32) };
            }
        }
    }

    /**
     * Provides a pointer to the framebuffer mapping.  Care must be taken not to
     * exceed the mapping size from map_len().  The mapping will be torn down
     * when this object is dropped.
     */
    pub unsafe fn map(&self) -> *mut u32 {
        self.buf as *mut u32
    }

    pub fn map_len(&self) -> usize {
        self.buf_size
    }

    pub fn pixel_layout(&self) -> PixelLayout {
        self.pixl
    }

    pub fn put(&self, x: u32, y: u32, red: u8, green: u8, blue: u8) {
        let offset = (4 * x + y * self.pitch) as usize;
        if offset > self.buf_size {
            return;
        }

        let pix = self.pixl.rgb_to_pix(red, green, blue);

        let pixp = unsafe { self.buf.add(offset) } as *mut u32;
        unsafe { std::ptr::write_volatile(pixp, pix) };
    }
}

impl Drop for Framebuffer {
    fn drop(&mut self) {
        assert!(!self.buf.is_null());

        assert!(unsafe { libc::munmap(self.buf, self.buf_size) } == 0);
    }
}

fn attr(fd: RawFd) -> Result<Attr> {
    let mut a = Attr {
        attr: unsafe { std::mem::zeroed() },
    };

    if unsafe { ioctl(fd, sys::FBIOGATTR, &mut a.attr) } < 0 {
        let e = std::io::Error::last_os_error();

        bail!("FBIOGATTR failed: {e}");
    }

    Ok(a)
}
