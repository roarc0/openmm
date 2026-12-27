use std::{
    error::Error,
    io::{Cursor, Seek},
    path::Path,
};

use byteorder::{LittleEndian, ReadBytesExt};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionKind {
    None,
    Zlib8,  // 8-byte header (compressed_size, uncompressed_size)
    Zlib48, // 48-byte header (complex MM6 variant)
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct LodData {
    pub kind: CompressionKind,
    pub data: Vec<u8>,
}

impl LodData {
    /// Decode recognized MM6 wrappers and borrow unwrapped bytes, including bitmaps.
    pub fn decode_or_raw(data: &[u8]) -> (CompressionKind, std::borrow::Cow<'_, [u8]>) {
        if let Ok(bytes) = decompress_with_8_bytes_header(data) {
            (CompressionKind::Zlib8, bytes.into())
        } else if let Ok(bytes) = decompress_with_48_bytes_header(data) {
            (CompressionKind::Zlib48, bytes.into())
        } else {
            (CompressionKind::None, data.into())
        }
    }
}

impl TryFrom<&[u8]> for LodData {
    type Error = Box<dyn Error>;
    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        let (kind, bytes) = Self::decode_or_raw(data);
        Ok(Self {
            kind,
            data: bytes.into_owned(),
        })
    }
}

fn decompress_with_48_bytes_header(data: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    if data.len() < 48 {
        return Err("data too short for 48-byte header".into());
    }
    let mut cursor = Cursor::new(data);
    cursor.seek(std::io::SeekFrom::Start(20))?;
    let compressed_size = cursor.read_u32::<LittleEndian>()? as usize;
    cursor.seek(std::io::SeekFrom::Current(16))?;
    let uncompressed_size = cursor.read_u32::<LittleEndian>()? as usize;
    crate::assets::zlib::decompress(&data[48..], compressed_size, uncompressed_size)
}

fn decompress_with_8_bytes_header(data: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    if data.len() < 8 {
        return Err("data too short for 8-byte header".into());
    }
    let header_compressed_size = u32::from_le_bytes(data[0..=3].try_into()?) as usize;
    let decompressed_size = u32::from_le_bytes(data[4..=7].try_into()?) as usize;
    let payload = &data[8..];
    // MM6 save LOD entries store total size (including header) in compressed_size.
    // Normal LOD entries store just the payload size. Handle both.
    let compressed_size = if header_compressed_size == data.len() {
        payload.len()
    } else {
        header_compressed_size
    };
    crate::assets::zlib::decompress(payload, compressed_size, decompressed_size)
}

impl LodData {
    /// Encode a new member with a canonical header.
    pub fn pack(&self) -> Vec<u8> {
        self.encode(None).expect("LOD payload exceeds format limits")
    }

    /// Re-encode an edited member with its original compression convention.
    /// Pass the same raw member that was supplied to TryFrom.
    pub fn pack_like(&self, original: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
        self.encode(Some(original))
    }

    fn encode(&self, original: Option<&[u8]>) -> Result<Vec<u8>, Box<dyn Error>> {
        let (header, compressed, expanded) = match self.kind {
            CompressionKind::None => return Ok(self.data.clone()),
            CompressionKind::Zlib8 => (8, 0, 4),
            CompressionKind::Zlib48 => (48, 20, 40),
        };
        let expanded_len = u32::try_from(self.data.len())?;
        let mut out = vec![0; header];
        let mut include_header = false;
        if let Some(raw) = original {
            out.copy_from_slice(raw.get(..header).ok_or("short compression header")?);
            let declared = u32::from_le_bytes(out[compressed..compressed + 4].try_into()?) as usize;
            include_header = header == 8 && declared == raw.len();
            if !include_header && declared != raw.len() - header {
                return Err("invalid original compressed size".into());
            }
        }
        let mut encoder = flate2::write::ZlibEncoder::new(out, flate2::Compression::default());
        std::io::Write::write_all(&mut encoder, &self.data)?;
        let mut out = encoder.finish()?;
        let len = if include_header { out.len() } else { out.len() - header };
        out[compressed..compressed + 4].copy_from_slice(&u32::try_from(len)?.to_le_bytes());
        out[expanded..expanded + 4].copy_from_slice(&expanded_len.to_le_bytes());
        Ok(out)
    }

    pub fn dump<Q>(&self, path: Q) -> Result<(), Box<dyn Error>>
    where
        Q: AsRef<Path>,
    {
        use std::fs::write;
        write(path, self.data.as_slice())?;
        Ok(())
    }
}

#[test]
fn edit_keeps_compression_conventions_and_opaque_header_bytes() {
    for (kind, total) in [
        (CompressionKind::Zlib8, false),
        (CompressionKind::Zlib8, true),
        (CompressionKind::Zlib48, false),
    ] {
        let mut raw = LodData {
            kind,
            data: vec![1; 100],
        }
        .pack();
        if total {
            let len = raw.len() as u32;
            raw[..4].copy_from_slice(&len.to_le_bytes());
        }
        let extended = matches!(kind, CompressionKind::Zlib48);
        if extended {
            raw[14] = 123;
        }
        let mut decoded = LodData::try_from(raw.as_slice()).unwrap();
        assert_eq!(decoded.data, vec![1; 100]);
        decoded.data.push(2);
        let packed = decoded.pack_like(&raw).unwrap();
        if extended {
            assert_eq!(packed[14], 123);
        } else {
            let size = u32::from_le_bytes(packed[..4].try_into().unwrap()) as usize;
            assert_eq!(size, if total { packed.len() } else { packed.len() - 8 });
        }
        assert_eq!(LodData::try_from(packed.as_slice()).unwrap().data, decoded.data);
    }
}
