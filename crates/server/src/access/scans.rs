//! Photographed and scanned pages, behind `ReadSetup`. A photo is kept at
//! most 2000 px on its long side as JPEG, upright; a JPEG already that
//! small is kept as it came. A PDF from a scanner is kept as it came.

use std::{fmt, io::Cursor};

use domain::ScanId;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, codecs::jpeg::JpegEncoder, imageops::FilterType};

use super::{ApiError, Can, ReadSetup};
use crate::store::{NewScan, StoredScan};

const LONG_SIDE: u32 = 2000;
const JPEG_QUALITY: u8 = 85;
const MAX_PDF: usize = 10 * 1024 * 1024;
/// The largest body `POST /api/scans` reads: a phone's full-size photo fits.
pub const MAX_UPLOAD: usize = 25 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    Heic,
    PdfTooLarge,
    Unsupported,
    Unreadable(String),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Heic => write!(
                f,
                "HEIC photos are not accepted. Send it as JPEG: on the iPhone, Settings > Camera > Formats > Most Compatible, \
                 or share the photo by WhatsApp or email first"
            ),
            Self::PdfTooLarge => write!(f, "a PDF may be at most 10 MB; scan it at a lower resolution or in parts"),
            Self::Unsupported => write!(f, "a scan is a JPEG, PNG or WebP photo, or a PDF"),
            Self::Unreadable(e) => write!(f, "the photo could not be read: {e}"),
        }
    }
}

/// What to keep of an uploaded page, told by its bytes, never by its name or Content-Type.
pub fn prepare(bytes: Vec<u8>) -> Result<NewScan, ScanError> {
    if bytes.starts_with(b"%PDF-") {
        if bytes.len() > MAX_PDF {
            return Err(ScanError::PdfTooLarge);
        }
        return Ok(NewScan { media_type: "application/pdf", bytes, size: None });
    }
    if is_heic(&bytes) {
        return Err(ScanError::Heic);
    }
    let format = image::guess_format(&bytes).map_err(|_| ScanError::Unsupported)?;
    if ![ImageFormat::Jpeg, ImageFormat::Png, ImageFormat::WebP].contains(&format) {
        return Err(ScanError::Unsupported);
    }
    let unreadable = |e: ImageError| ScanError::Unreadable(e.to_string());
    let mut decoder = ImageReader::with_format(Cursor::new(&bytes), format).into_decoder().map_err(unreadable)?;
    let orientation = decoder.orientation().map_err(unreadable)?;
    let (width, height) = decoder.dimensions();
    if format == ImageFormat::Jpeg && width.max(height) <= LONG_SIDE {
        drop(decoder);
        return Ok(NewScan { media_type: "image/jpeg", bytes, size: Some((width, height)) });
    }
    let mut image = DynamicImage::from_decoder(decoder).map_err(unreadable)?;
    image.apply_orientation(orientation);
    if image.width().max(image.height()) > LONG_SIDE {
        image = image.resize(LONG_SIDE, LONG_SIDE, FilterType::Triangle);
    }
    let rgb = image.to_rgb8();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY).encode_image(&rgb).map_err(unreadable)?;
    Ok(NewScan { media_type: "image/jpeg", bytes: jpeg, size: Some(rgb.dimensions()) })
}

/// An ISO-BMFF file whose brand is HEIF's, as iPhones save photos.
fn is_heic(bytes: &[u8]) -> bool {
    const BRANDS: [&[u8; 4]; 8] = [b"heic", b"heix", b"hevc", b"hevx", b"heim", b"heis", b"mif1", b"msf1"];
    bytes.len() >= 12 && &bytes[4..8] == b"ftyp" && BRANDS.iter().any(|brand| &bytes[8..12] == *brand)
}

impl Can<ReadSetup> {
    /// Keeps a page as `prepare` makes it. The same page twice keeps one copy.
    pub async fn upload_scan(&self, bytes: Vec<u8>) -> Result<ScanId, ApiError> {
        let prepared = tokio::task::spawn_blocking(move || prepare(bytes))
            .await
            .unwrap_or_else(|e| Err(ScanError::Unreadable(e.to_string())))
            .map_err(ApiError::Scan)?;
        Ok(self.app.store.add_scan(&prepared, self.acting_by(|may| may.read_setup)).await?)
    }

    /// For the board, and for whoever uploaded it.
    pub async fn scan(&self, id: ScanId) -> Result<StoredScan, ApiError> {
        let scan = self.app.store.scan(id).await?.ok_or(ApiError::NotFound)?;
        if !self.viewer.may.read_board && self.actor(|actor| *actor == scan.by).is_none() {
            return Err(ApiError::Forbidden("a scan is for the board and whoever uploaded it"));
        }
        Ok(scan)
    }
}

#[cfg(test)]
mod tests {
    use image::ImageFormat;

    use super::*;
    use crate::testing::photo;

    fn kept(bytes: Vec<u8>) -> NewScan {
        prepare(bytes).unwrap()
    }

    #[test]
    fn a_large_photo_is_kept_as_a_jpeg_at_most_2000_px_long() {
        let scan = kept(photo(3000, 1500, ImageFormat::Png));
        assert_eq!((scan.media_type, scan.size), ("image/jpeg", Some((2000, 1000))));
        assert_eq!(image::guess_format(&scan.bytes).unwrap(), ImageFormat::Jpeg);
        assert_eq!(kept(photo(1200, 2400, ImageFormat::WebP)).size, Some((1000, 2000)));
    }

    #[test]
    fn a_phone_photo_taken_sideways_is_turned_upright() {
        use image::ImageEncoder;
        // TIFF, little-endian, one IFD entry: Orientation (0x0112) = 6, rotate 90 degrees clockwise.
        let exif = [b"II*\0".as_slice(), &[8, 0, 0, 0, 1, 0, 0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0]].concat();
        let pixels = image::RgbImage::from_pixel(3000, 1000, image::Rgb([200, 210, 190]));
        let mut sideways = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut sideways, 90);
        encoder.set_exif_metadata(exif).unwrap();
        encoder.write_image(&pixels, 3000, 1000, image::ExtendedColorType::Rgb8).unwrap();
        let scan = kept(sideways);
        assert_eq!(scan.size, Some((667, 2000)), "portrait, as the phone showed it");
    }

    #[test]
    fn a_small_jpeg_is_kept_as_it_came_and_a_small_png_becomes_a_jpeg() {
        let jpeg = photo(800, 600, ImageFormat::Jpeg);
        assert_eq!(kept(jpeg.clone()).bytes, jpeg);
        let png = kept(photo(800, 600, ImageFormat::Png));
        assert_eq!((png.media_type, png.size), ("image/jpeg", Some((800, 600))));
    }

    #[test]
    fn a_pdf_is_kept_as_it_came_up_to_10_mb() {
        let pdf = b"%PDF-1.7 a scanned page".to_vec();
        assert_eq!((kept(pdf.clone()).media_type, kept(pdf.clone()).bytes), ("application/pdf", pdf));
        let mut large = b"%PDF-1.7".to_vec();
        large.resize(MAX_PDF + 1, b' ');
        assert_eq!(prepare(large).err(), Some(ScanError::PdfTooLarge));
    }

    #[test]
    fn heic_and_anything_else_are_refused_with_what_to_do() {
        let mut heic = vec![0, 0, 0, 24];
        heic.extend_from_slice(b"ftypheic\0\0\0\0mif1heic");
        let refused = prepare(heic).err().unwrap();
        assert_eq!(refused, ScanError::Heic);
        assert!(refused.to_string().contains("Most Compatible"), "{refused}");
        assert_eq!(prepare(b"just text".to_vec()).err(), Some(ScanError::Unsupported));
        assert_eq!(prepare(b"BM\x3a\0\0\0\0\0\0\0a bitmap".to_vec()).err(), Some(ScanError::Unsupported));
    }
}
