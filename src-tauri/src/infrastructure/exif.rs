//! Leitura de metadados de imagem (PV-018): dimensões e EXIF.
//!
//! Parser próprio, sem dependência externa, sobre os primeiros
//! 512 KiB do arquivo (cabeçalhos e EXIF ficam no início):
//! - dimensões: PNG (IHDR), GIF, BMP, WebP (VP8X/VP8/VP8L) e JPEG
//!   (segmentos SOF);
//! - EXIF em JPEG (APP1 "Exif"): data de captura
//!   (DateTimeOriginal, com DateTime de reserva), fabricante e modelo
//!   da câmera e dimensões em pixels quando presentes.
//!
//! Arquivo sem EXIF ou formato não reconhecido devolve metadados
//! vazios — nunca é erro de importação.

use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImageMetadata {
    pub width: Option<i64>,
    pub height: Option<i64>,
    /// ISO 8601 local da captura, ex.: `2026-12-28T10:30:00`.
    pub taken_at: Option<String>,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    /// Orientação EXIF (tag 0x0112, 1–8) quando presente.
    pub orientation: Option<u16>,
}

const HEADER_LIMIT: usize = 512 * 1024;

pub fn read_image_metadata(path: &Path) -> ImageMetadata {
    let mut buffer = Vec::new();
    if let Ok(file) = std::fs::File::open(path) {
        let _ = file.take(HEADER_LIMIT as u64).read_to_end(&mut buffer);
    }
    parse_image_metadata(&buffer)
}

pub fn parse_image_metadata(data: &[u8]) -> ImageMetadata {
    let mut metadata = ImageMetadata::default();
    if data.len() < 8 {
        return metadata;
    }
    if data.starts_with(&[0x89, b'P', b'N', b'G']) {
        // IHDR: largura/altura big-endian nos bytes 16..24.
        if data.len() >= 24 {
            metadata.width =
                Some(u32::from_be_bytes([data[16], data[17], data[18], data[19]]) as i64);
            metadata.height =
                Some(u32::from_be_bytes([data[20], data[21], data[22], data[23]]) as i64);
        }
    } else if data.starts_with(b"GIF8") {
        if data.len() >= 10 {
            metadata.width = Some(u16::from_le_bytes([data[6], data[7]]) as i64);
            metadata.height = Some(u16::from_le_bytes([data[8], data[9]]) as i64);
        }
    } else if data.starts_with(b"BM") {
        if data.len() >= 26 {
            metadata.width =
                Some(i32::from_le_bytes([data[18], data[19], data[20], data[21]]) as i64);
            metadata.height =
                Some(i32::from_le_bytes([data[22], data[23], data[24], data[25]]).abs() as i64);
        }
    } else if data.len() >= 30 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        parse_webp(data, &mut metadata);
    } else if data.starts_with(&[0xFF, 0xD8]) {
        parse_jpeg(data, &mut metadata);
    }
    if metadata.width == Some(0) {
        metadata.width = None;
    }
    if metadata.height == Some(0) {
        metadata.height = None;
    }
    metadata
}

fn parse_webp(data: &[u8], metadata: &mut ImageMetadata) {
    match &data[12..16] {
        b"VP8X" if data.len() >= 30 => {
            let width = 1 + u32::from_le_bytes([data[24], data[25], data[26], 0]);
            let height = 1 + u32::from_le_bytes([data[27], data[28], data[29], 0]);
            metadata.width = Some(width as i64);
            metadata.height = Some(height as i64);
        }
        b"VP8 " if data.len() >= 30 => {
            // Frame tag (3) + magic (3) + escala/dimensões (4).
            let width = u16::from_le_bytes([data[26], data[27]]) & 0x3FFF;
            let height = u16::from_le_bytes([data[28], data[29]]) & 0x3FFF;
            metadata.width = Some(width as i64);
            metadata.height = Some(height as i64);
        }
        b"VP8L" if data.len() >= 25 => {
            let bits = u32::from_le_bytes([data[21], data[22], data[23], data[24]]);
            metadata.width = Some((bits & 0x3FFF) as i64 + 1);
            metadata.height = Some(((bits >> 14) & 0x3FFF) as i64 + 1);
        }
        _ => {}
    }
}

fn parse_jpeg(data: &[u8], metadata: &mut ImageMetadata) {
    let mut offset = 2usize;
    while offset + 4 <= data.len() {
        if data[offset] != 0xFF {
            break;
        }
        let marker = data[offset + 1];
        if marker == 0xDA || marker == 0xD9 {
            break; // início dos dados da imagem / fim
        }
        let length = u16::from_be_bytes([data[offset + 2], data[offset + 3]]) as usize;
        if length < 2 || offset + 2 + length > data.len() {
            break;
        }
        let segment = &data[offset + 4..offset + 2 + length];
        match marker {
            0xE1 if segment.starts_with(b"Exif\0\0") => {
                parse_tiff(&segment[6..], metadata);
            }
            // SOF0/SOF1/SOF2: precisão(1), altura(2), largura(2).
            0xC0..=0xC2 if segment.len() >= 5 => {
                metadata.height = Some(u16::from_be_bytes([segment[1], segment[2]]) as i64);
                metadata.width = Some(u16::from_be_bytes([segment[3], segment[4]]) as i64);
            }
            _ => {}
        }
        offset += 2 + length;
    }
}

struct Tiff<'a> {
    data: &'a [u8],
    little_endian: bool,
}

impl Tiff<'_> {
    fn u16_at(&self, offset: usize) -> Option<u16> {
        let bytes = self.data.get(offset..offset + 2)?;
        Some(if self.little_endian {
            u16::from_le_bytes([bytes[0], bytes[1]])
        } else {
            u16::from_be_bytes([bytes[0], bytes[1]])
        })
    }

    fn u32_at(&self, offset: usize) -> Option<u32> {
        let bytes = self.data.get(offset..offset + 4)?;
        Some(if self.little_endian {
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        } else {
            u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        })
    }

    /// Valor bruto de uma entrada do IFD (inline ou por offset).
    fn entry_value(&self, entry_offset: usize) -> Option<(u16, u32, Vec<u8>)> {
        let tag = self.u16_at(entry_offset)?;
        let field_type = self.u16_at(entry_offset + 2)?;
        let count = self.u32_at(entry_offset + 4)?;
        let type_size = match field_type {
            1 | 2 | 6 | 7 => 1,
            3 | 8 => 2,
            4 | 9 | 11 => 4,
            5 | 10 | 12 => 8,
            _ => return None,
        };
        let total = (count as usize).checked_mul(type_size)?;
        let bytes = if total <= 4 {
            self.data
                .get(entry_offset + 8..entry_offset + 8 + total)?
                .to_vec()
        } else {
            let value_offset = self.u32_at(entry_offset + 8)? as usize;
            self.data.get(value_offset..value_offset + total)?.to_vec()
        };
        Some((tag, count, bytes))
    }

    fn ascii(&self, entry_offset: usize) -> Option<String> {
        let (_, _, bytes) = self.entry_value(entry_offset)?;
        let text: String = bytes
            .into_iter()
            .take_while(|byte| *byte != 0)
            .map(|byte| byte as char)
            .collect();
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    }

    fn long(&self, entry_offset: usize) -> Option<i64> {
        let (_, _, bytes) = self.entry_value(entry_offset)?;
        if bytes.len() >= 4 {
            let value = if self.little_endian {
                u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
            } else {
                u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
            };
            Some(value as i64)
        } else if bytes.len() >= 2 {
            let value = if self.little_endian {
                u16::from_le_bytes([bytes[0], bytes[1]])
            } else {
                u16::from_be_bytes([bytes[0], bytes[1]])
            };
            Some(value as i64)
        } else {
            None
        }
    }

    fn read_ifd(&self, offset: usize, metadata: &mut ImageMetadata, is_exif: bool) {
        let Some(count) = self.u16_at(offset) else {
            return;
        };
        for index in 0..count as usize {
            let entry = offset + 2 + index * 12;
            let Some(tag) = self.u16_at(entry) else {
                continue;
            };
            match tag {
                0x010F if !is_exif => metadata.camera_make = self.ascii(entry),
                0x0110 if !is_exif => metadata.camera_model = self.ascii(entry),
                0x0112 if !is_exif => {
                    metadata.orientation = self
                        .long(entry)
                        .and_then(|value| u16::try_from(value).ok())
                        .filter(|value| (1..=8).contains(value));
                }
                0x0132 if !is_exif && metadata.taken_at.is_none() => {
                    metadata.taken_at = self.ascii(entry).and_then(|text| exif_date_to_iso(&text));
                }
                0x8769 if !is_exif => {
                    if let Some(exif_offset) = self.long(entry) {
                        self.read_ifd(exif_offset as usize, metadata, true);
                    }
                }
                0x9003 if is_exif => {
                    if let Some(date) = self.ascii(entry).and_then(|text| exif_date_to_iso(&text)) {
                        metadata.taken_at = Some(date);
                    }
                }
                0xA002 if is_exif && metadata.width.is_none() => {
                    metadata.width = self.long(entry);
                }
                0xA003 if is_exif && metadata.height.is_none() => {
                    metadata.height = self.long(entry);
                }
                _ => {}
            }
        }
    }
}

fn parse_tiff(data: &[u8], metadata: &mut ImageMetadata) {
    if data.len() < 8 {
        return;
    }
    let little_endian = match &data[0..2] {
        b"II" => true,
        b"MM" => false,
        _ => return,
    };
    let tiff = Tiff {
        data,
        little_endian,
    };
    if tiff.u16_at(2) != Some(42) {
        return;
    }
    if let Some(ifd0) = tiff.u32_at(4) {
        tiff.read_ifd(ifd0 as usize, metadata, false);
    }
}

/// `2026:12:28 10:30:00` -> `2026-12-28T10:30:00`.
fn exif_date_to_iso(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    if bytes.len() < 19 || bytes[4] != b':' || bytes[7] != b':' || bytes[10] != b' ' {
        return None;
    }
    let digits = |range: std::ops::Range<usize>| -> Option<&str> {
        let part = text.get(range)?;
        part.chars().all(|c| c.is_ascii_digit()).then_some(part)
    };
    Some(format!(
        "{}-{}-{}T{}:{}:{}",
        digits(0..4)?,
        digits(5..7)?,
        digits(8..10)?,
        digits(11..13)?,
        digits(14..16)?,
        digits(17..19)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_dimensions() {
        let mut data = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        data.extend_from_slice(&[0, 0, 0, 13]);
        data.extend_from_slice(b"IHDR");
        data.extend_from_slice(&1920u32.to_be_bytes());
        data.extend_from_slice(&1080u32.to_be_bytes());
        let metadata = parse_image_metadata(&data);
        assert_eq!(metadata.width, Some(1920));
        assert_eq!(metadata.height, Some(1080));
        assert_eq!(metadata.taken_at, None);
    }

    #[test]
    fn unknown_format_has_no_metadata() {
        assert_eq!(
            parse_image_metadata(b"plain text file"),
            ImageMetadata::default()
        );
        assert_eq!(parse_image_metadata(&[]), ImageMetadata::default());
    }

    /// JPEG mínimo com EXIF little-endian: Make, Model, DateTime e
    /// DateTimeOriginal no sub-IFD.
    fn jpeg_with_exif() -> Vec<u8> {
        // TIFF: header(8) + IFD0 em 8 (4 entradas) + ExifIFD + strings.
        let mut tiff: Vec<u8> = Vec::new();
        tiff.extend_from_slice(b"II");
        tiff.extend_from_slice(&42u16.to_le_bytes());
        tiff.extend_from_slice(&8u32.to_le_bytes()); // IFD0 em 8
        // IFD0: 4 entradas * 12 + count(2) + next(4) = 54 bytes -> fim em 62.
        // ExifIFD em 62: 1 entrada -> 18 bytes -> strings em 80.
        let strings_offset = 80u32;
        let make = b"Canon\0";
        let model = b"Canon EOS R50\0";
        let datetime = b"2026:12:20 09:00:00\0";
        let original = b"2026:12:19 18:30:45\0";
        let make_offset = strings_offset;
        let model_offset = make_offset + make.len() as u32;
        let datetime_offset = model_offset + model.len() as u32;
        let original_offset = datetime_offset + datetime.len() as u32;

        let entry = |tiff: &mut Vec<u8>, tag: u16, field_type: u16, count: u32, value: u32| {
            tiff.extend_from_slice(&tag.to_le_bytes());
            tiff.extend_from_slice(&field_type.to_le_bytes());
            tiff.extend_from_slice(&count.to_le_bytes());
            tiff.extend_from_slice(&value.to_le_bytes());
        };
        tiff.extend_from_slice(&4u16.to_le_bytes());
        entry(&mut tiff, 0x010F, 2, make.len() as u32, make_offset);
        entry(&mut tiff, 0x0110, 2, model.len() as u32, model_offset);
        entry(&mut tiff, 0x0132, 2, datetime.len() as u32, datetime_offset);
        entry(&mut tiff, 0x8769, 4, 1, 62); // ponteiro ExifIFD
        tiff.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(tiff.len(), 62);
        tiff.extend_from_slice(&1u16.to_le_bytes());
        entry(&mut tiff, 0x9003, 2, original.len() as u32, original_offset);
        tiff.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(tiff.len(), 80);
        tiff.extend_from_slice(make);
        tiff.extend_from_slice(model);
        tiff.extend_from_slice(datetime);
        tiff.extend_from_slice(original);

        let mut jpeg = vec![0xFF, 0xD8];
        let app1_len = (2 + 6 + tiff.len()) as u16;
        jpeg.extend_from_slice(&[0xFF, 0xE1]);
        jpeg.extend_from_slice(&app1_len.to_be_bytes());
        jpeg.extend_from_slice(b"Exif\0\0");
        jpeg.extend_from_slice(&tiff);
        // SOF0: 4000x3000
        jpeg.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
        jpeg.extend_from_slice(&3000u16.to_be_bytes());
        jpeg.extend_from_slice(&4000u16.to_be_bytes());
        jpeg.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
        jpeg.extend_from_slice(&[0xFF, 0xD9]);
        jpeg
    }

    #[test]
    fn jpeg_exif_camera_date_and_dimensions() {
        let metadata = parse_image_metadata(&jpeg_with_exif());
        assert_eq!(metadata.camera_make.as_deref(), Some("Canon"));
        assert_eq!(metadata.camera_model.as_deref(), Some("Canon EOS R50"));
        // DateTimeOriginal tem prioridade sobre DateTime.
        assert_eq!(metadata.taken_at.as_deref(), Some("2026-12-19T18:30:45"));
        assert_eq!(metadata.width, Some(4000));
        assert_eq!(metadata.height, Some(3000));
    }

    #[test]
    fn jpeg_without_exif_still_has_dimensions() {
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08];
        jpeg.extend_from_slice(&600u16.to_be_bytes());
        jpeg.extend_from_slice(&800u16.to_be_bytes());
        jpeg.extend_from_slice(&[0x01, 0x01, 0x11, 0x00, 0xFF, 0xD9]);
        let metadata = parse_image_metadata(&jpeg);
        assert_eq!(metadata.width, Some(800));
        assert_eq!(metadata.height, Some(600));
        assert_eq!(metadata.camera_make, None);
        assert_eq!(metadata.taken_at, None);
    }
}
