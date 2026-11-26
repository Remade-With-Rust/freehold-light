//! The integration tests, one module per file, linked into one test binary.
//! `tests/sr2_heap.rs` stays a binary of its own: it installs dhat as the global allocator.

mod body_corpus;
mod canon_pentax_corpus;
mod corpus;
mod coverage_sweep_corpus;
mod cr3_corpus;
mod cr3_variants;
mod crw_corpus;
mod crx_properties;
mod dng;
mod lossy_dng;
mod nrw_be16;
mod olympus_samsung_corpus;
mod rendered_dng;
mod robust;
mod sony_leica_corpus;
mod sony_lens_inventory;
mod sparse_corpus;
mod vendor_robust;

/// A camera's embedded JPEG as 8-bit RGB (a greyscale one spread to RGB), for the corpus tests to
/// compare a decoded raw against: (samples, width, height). rusty_jpeg in its default mode, as
/// zune-jpeg (not strict) decoded these before the house crate migration.
pub(crate) fn jpeg_rgb8(jpeg: &[u8]) -> (Vec<u8>, usize, usize) {
    use rusty_jpeg::decode::{Decoder, PixelFormat};
    let mut d = Decoder::new(jpeg);
    let px = d.decode().unwrap();
    let info = d.info().unwrap();
    let px = match info.pixel_format {
        PixelFormat::RGB24 => px,
        PixelFormat::L8 => px.iter().flat_map(|&v| [v, v, v]).collect(),
        other => panic!("a camera JPEG as {other:?}"),
    };
    (px, usize::from(info.width), usize::from(info.height))
}
