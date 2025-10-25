/*
 * Copyright 2025 Oxide Computer Company
 */

#![allow(non_camel_case_types)]

use libc::c_int;

/*
 * From "sys/visual_io.h":
 */

pub const VIOC: c_int = (b'V' as c_int) << 8;

pub const VIS_GETIDENTIFIER: c_int = VIOC | 0;
pub const VIS_MAXNAMELEN: usize = 128;

#[repr(C)]
pub struct vis_identifier {
    pub name: [u8; VIS_MAXNAMELEN],
}

/*
 * From "sys/kd.h":
 */

pub const KDIOC: c_int = (b'K' as c_int) << 8;

pub const KDGETMODE: c_int = KDIOC | 9;
pub const KDSETMODE: c_int = KDIOC | 10;

pub const KD_TEXT: c_int = 0;
pub const KD_GRAPHICS: c_int = 1;
pub const KD_RESETTEXT: c_int = 2;

/*
 * From "sys/fbio.h".  See also: fbio(4I).
 */

pub const FIOC: c_int = (b'F' as c_int) << 8;

pub const FBIOGTYPE: c_int = FIOC | 0;

pub const FB_ATTR_NDEVSPECIFIC: usize = 8;
pub const FB_ATTR_NEMUTYPES: usize = 4;

#[derive(Debug, Clone)]
#[repr(C)]
pub struct fbtype {
    pub fb_type: c_int,
    pub fb_height: c_int,
    pub fb_width: c_int,
    pub fb_depth: c_int, /* bits per pixel */
    pub fb_cmsize: c_int,
    pub fb_size: c_int, /* size in bytes */
}

#[derive(Debug, Clone)]
#[repr(C)]
pub struct fbsattr {
    pub flags: c_int,
    pub emu_type: c_int,
    pub dev_specific: [c_int; FB_ATTR_NDEVSPECIFIC],
}

pub const FBIOGATTR: c_int = FIOC | 6;

#[derive(Debug, Clone)]
#[repr(C)]
pub struct fbgattr {
    pub real_type: c_int,
    pub owner: c_int,
    pub fbtype: fbtype,
    pub sattr: fbsattr,
    pub emu_types: [c_int; FB_ATTR_NEMUTYPES],
}

/*
 * Frame buffer type codes (fb_type):
 */
pub const FBTYPE_NOTYPE: c_int = -1; /* for backwards compatibility */
pub const FBTYPE_SUN1BW: c_int = 0; /* Multibus mono */
pub const FBTYPE_SUN1COLOR: c_int = 1; /* Multibus color */
pub const FBTYPE_SUN2BW: c_int = 2; /* memory mono */
pub const FBTYPE_SUN2COLOR: c_int = 3; /* color w/rasterop chips */
pub const FBTYPE_SUN2GP: c_int = 4; /* GP1/GP2 */
pub const FBTYPE_SUN5COLOR: c_int = 5; /* RoadRunner accelerator */
pub const FBTYPE_SUN3COLOR: c_int = 6; /* memory color */
pub const FBTYPE_MEMCOLOR: c_int = 7; /* memory 24-bit */
pub const FBTYPE_SUN4COLOR: c_int = 8; /* memory color w/overlay */

pub const FBTYPE_NOTSUN1: c_int = 9; /* reserved for customer */
pub const FBTYPE_NOTSUN2: c_int = 10; /* reserved for customer */
pub const FBTYPE_NOTSUN3: c_int = 11; /* reserved for customer */

pub const FBTYPE_SUNFAST_COLOR: c_int = 12; /* accelerated 8bit */
pub const FBTYPE_SUNROP_COLOR: c_int = 13; /* MEMCOLOR with rop h/w */
pub const FBTYPE_SUNFB_VIDEO: c_int = 14; /* Simple video mixing */
pub const FBTYPE_SUNGIFB: c_int = 15; /* medical image */
pub const FBTYPE_SUNGPLAS: c_int = 16; /* plasma panel */
pub const FBTYPE_SUNGP3: c_int = 17; /* cg12 running gpsi microcode */
pub const FBTYPE_SUNGT: c_int = 18; /* gt graphics accelerator */
pub const FBTYPE_SUNLEO: c_int = 19; /* zx graphics accelerator */
pub const FBTYPE_MDICOLOR: c_int = 20; /* cgfourteen framebuffer */

#[derive(Debug, Clone)]
#[repr(C)]
pub struct gfxfb_info {
    pub terminal_origin_x: u16,
    pub terminal_origin_y: u16,
    pub pitch: u32,
    pub font_width: u16,
    pub font_height: u16,
    pub red_mask_size: u8,
    pub red_field_position: u8,
    pub green_mask_size: u8,
    pub green_field_position: u8,
    pub blue_mask_size: u8,
    pub blue_field_position: u8,
}
