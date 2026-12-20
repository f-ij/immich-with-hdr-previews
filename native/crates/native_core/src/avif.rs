use rs_vips::VipsImage as Image;
use rs_vips::enums::{ForeignHeifCompression, ForeignSubsample};
use rs_vips::voption::{Setter, VOption};

use crate::colour;
use crate::io::Effort;
use crate::vips::Result;

fn effort_level(effort: Effort) -> i32 {
    match effort {
        Effort::Low => 2,
        Effort::Medium => 4,
        Effort::High => 6,
        Effort::Max => 8,
    }
}

/// Encodes an image to AVIF via libvips' `heifsave` using 4:2:0 subsampling
/// (for hardware AV1 decode compatibility) and 10-bit depth for CICP HDR inputs.
pub(crate) fn save(image: &Image, path: &str, options: VOption, effort: Effort) -> Result<()> {
    let is_hdr = colour::cicp(image)?.is_some();
    let bitdepth = if is_hdr { 10 } else { 8 };

    image.heifsave_with_opts(
        path,
        options
            .set("compression", ForeignHeifCompression::Av1 as i32)
            .set("bitdepth", bitdepth)
            .set("effort", effort_level(effort))
            .set("subsample_mode", ForeignSubsample::On as i32),
    )?;
    Ok(())
}
