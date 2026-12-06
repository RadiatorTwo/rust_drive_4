//! What Test Drive 4 adds to the Glide renderer (`GlideExt`).
//!
//! Skid marks: the game draws them (and the dark patches under the wheels at the start) with
//! a dark grey YIQ_422 texture, which has no alpha. With the alpha combine taking the texture's
//! alpha, they came out as opaque black bands and boxes. The texture gets an alpha here: the
//! darker a texel, the denser the rubber, so the road shows through. The marks are made of
//! pieces that overlap; each pixel is darkened only once (`GlideExt::once`).
//!
//! Each picture waits for its turn before it is shown (`crate::pace`).

use win32::GlideExt;

/// The skid mark texture: its download's hash (`hd::hash` of format, size and texels: YIQ_422,
/// 64x32).
const SKID: u64 = 0x02a6_3c76_943f_1bef;

/// Alpha of the darkest skid mark texel; lighter texels get less.
const SKID_ALPHA: u8 = 150;

pub struct Ext;

impl GlideExt for Ext {
    fn recolour(&self, key: u64, rgba: &mut [u8]) {
        if key != SKID {
            return;
        }
        for p in rgba.chunks_exact_mut(4) {
            // the texture is grey: its luminance from 0 (black) to about 116 (0x74)
            let lum = p[..3].iter().map(|&c| c as u32).sum::<u32>() / 3;
            p[3] = SKID_ALPHA.saturating_sub(lum.min(255) as u8);
        }
    }

    /// The skid marks are pieces that overlap: each pixel darkened once.
    fn once(&self, key: u64) -> bool {
        key == SKID
    }

    fn before_shown(&self) {
        crate::pace::picture();
    }
}

pub static EXT: Ext = Ext;
