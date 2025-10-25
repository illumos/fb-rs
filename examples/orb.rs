/*
 * Copyright 2025 Oxide Computer Company
 */

use anyhow::Result;
use illumos_fb::{Framebuffer, Mode};

fn main() -> Result<()> {
    let fb = Framebuffer::open_default()?;

    println!("fb id = {:?}", fb.id());

    let mode = fb.mode()?;
    println!("fb mode = {mode:?}");

    let attr = fb.attr()?;
    println!("fb attr = {attr:#?}");

    let info = attr.info();
    println!("fb info = {info:#?}");

    fb.mode_set(Mode::Graphics)?;

    println!("fb is {} x {}", fb.width(), fb.height());

    let mut going_up = true;
    let mut i = 0;

    loop {
        for y in 0..fb.height() {
            for x in 0..fb.width() {
                fb.put(x, y, i, i, i);
            }
        }

        if going_up {
            if i >= 255 {
                going_up = false;
                i = 254;
            } else {
                i += 1;
            }
        } else {
            if i <= 0 {
                break;
            } else {
                i -= 1;
            }
        }
    }

    fb.clear();

    fb.mode_set(Mode::ResetText)?;

    Ok(())
}
