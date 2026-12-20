#![cfg(feature = "server")]

use native_core::colour::{self, Colour, Linear, Profile};
use native_core::image::{Bitmap, Decode, Fit, Transform};
use native_core::io::{Effort, Encode, Format, Source};
use native_core::vips;
use rs_vips::VipsImage as Image;
use rs_vips::enums::BandFormat;

fn tempdir(name: &str) -> String {
    let directory =
        std::env::temp_dir().join(format!("native-core-avif-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    directory.to_str().unwrap().to_owned()
}

fn decode_options(profile: Profile) -> Decode {
    Decode {
        profile,
        strict: true,
        size: None,
        orientation: None,
    }
}

fn encode_avif() -> Encode {
    Encode {
        format: Format::Avif,
        quality: 80,
        progressive: false,
        effort: Effort::Low,
        decoding_tier: 0,
    }
}

fn transform(size: Option<u32>) -> Transform {
    Transform {
        crop: None,
        steps: vec![],
        size,
        fit: Fit::Outside,
    }
}

#[test]
fn writes_sdr_avif_with_profile_and_dimensions() {
    vips::init().unwrap();
    let pixels: Vec<u8> = (0..120 * 60).flat_map(|_| [200u8, 120, 60]).collect();
    let image = Image::new_from_memory_copy(&pixels, 120, 60, 3, BandFormat::Uchar).unwrap();
    let png = image.write_to_buffer(".png").unwrap();
    let bitmap = Bitmap::decode(Source::Buffer(&png), &decode_options(Profile::Srgb)).unwrap();

    let directory = tempdir("sdr");
    let path = format!("{directory}/out.avif");
    bitmap
        .save(&transform(Some(60)), encode_avif(), &path)
        .unwrap();

    let written = Source::File(&path).open(true).unwrap();
    assert_eq!((written.get_width(), written.get_height()), (120, 60));
    assert_eq!(Colour::of(&written, Profile::Srgb).unwrap(), Colour::Sdr(Profile::Srgb));
    assert_ne!(written.get_typeof("icc-profile-data").unwrap(), 0);
    assert_eq!(written.get_typeof("exif-data").unwrap(), 0);

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn preserves_hdr_pq_cicp_and_brightness_in_avif() {
    vips::init().unwrap();
    let pq = include_bytes!("../../codecs/tests/fixtures/pq.avif");
    let bitmap = Bitmap::decode(Source::Buffer(pq), &decode_options(Profile::Srgb)).unwrap();

    let directory = tempdir("hdr");
    let path = format!("{directory}/out.avif");
    bitmap
        .save(&transform(None), encode_avif(), &path)
        .unwrap();

    let written = Source::File(&path).open(true).unwrap();
    assert_eq!(Colour::of(&written, Profile::Srgb).unwrap(), Colour::Pq);
    assert!(colour::cicp(&written).unwrap().is_some());

    // Synthetic bright HDR image (> reference white) should survive linear -> PQ -> AVIF -> linear round-trip
    let width = 64;
    let height = 32;
    let samples: Vec<u8> = (0..width * height)
        .flat_map(|i| if i % width < 32 { [4.0f32, 2.0, 1.0] } else { [0.05f32, 0.05, 0.05] })
        .flat_map(f32::to_ne_bytes)
        .collect();
    let linear = Image::new_from_memory_copy(&samples, width, height, 3, BandFormat::Float).unwrap();
    let pq_img = Colour::Pq.encode(&Linear::scrgb(linear)).unwrap();
    let png = pq_img.write_to_buffer(".png").unwrap();
    let synth_bitmap = Bitmap::decode(Source::Buffer(&png), &decode_options(Profile::Srgb)).unwrap();

    let synth_path = format!("{directory}/synth.avif");
    synth_bitmap
        .save(&transform(None), encode_avif(), &synth_path)
        .unwrap();

    let synth_written = Source::File(&synth_path).open(true).unwrap();
    assert_eq!(Colour::of(&synth_written, Profile::Srgb).unwrap(), Colour::Pq);
    let roundtrip_linear = Linear::new(&synth_written).unwrap();
    let values: Vec<f32> = vips::read(roundtrip_linear.image()).unwrap();
    // Sample bright left half center pixel (x=16, y=16)
    let idx = ((16 * width + 16) * 3) as usize;
    assert!(values[idx] > 3.0, "expected bright HDR red > 3.0, got {}", values[idx]);

    std::fs::remove_dir_all(directory).unwrap();
}
