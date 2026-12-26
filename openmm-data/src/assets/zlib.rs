use flate2::Compression;
use flate2::bufread::ZlibDecoder;
use flate2::write::ZlibEncoder;
use std::{
    error::Error,
    io::{BufReader, Cursor, Read, Write},
};

/// Compress `data` with zlib (default level). Used by `LodWriter` to store compressed entries.
pub(crate) fn compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap_or(());
    encoder.finish().unwrap_or_default()
}

pub fn decompress(data: &[u8], compressed_size: usize, uncompressed_size: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    check_size(data.len(), compressed_size)?;
    let uncompressed_data = decompress_zlib(data, uncompressed_size)?;
    check_size(uncompressed_data.len(), uncompressed_size)?;
    Ok(uncompressed_data)
}

fn decompress_zlib(data: &[u8], reserve_size: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let reader: BufReader<_> = BufReader::new(Cursor::new(data));
    // Both lengths come from the file. Do not preallocate an unchecked
    // declaration or inflate beyond the first byte proving a size mismatch.
    let mut z = ZlibDecoder::new(reader).take((reserve_size as u64).saturating_add(1));
    let mut buf: Vec<u8> = Vec::with_capacity(reserve_size.min(64 * 1024));
    z.read_to_end(&mut buf)?;
    Ok(buf)
}

fn check_size(size: usize, expected_size: usize) -> Result<(), Box<dyn Error>> {
    if size != expected_size {
        return Err(format!("Expected  data size: {}B, actual size: {}B", expected_size, size).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::ZlibEncoder;
    use std::io::Write;

    fn zlib_compress(data: &[u8]) -> Vec<u8> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn decompress_round_trips() {
        let original = b"Hello, World! This is test data for zlib decompression.";
        let compressed = zlib_compress(original);
        let result = decompress(&compressed, compressed.len(), original.len()).unwrap();
        assert_eq!(result, original);
    }

    #[test]
    fn decompress_wrong_compressed_size_fails() {
        let original = b"test data";
        let compressed = zlib_compress(original);
        let wrong_size = compressed.len() + 1;
        let result = decompress(&compressed, wrong_size, original.len());
        assert!(result.is_err());
    }

    #[test]
    fn decompress_wrong_uncompressed_size_fails() {
        let original = b"test data";
        let compressed = zlib_compress(original);
        let result = decompress(&compressed, compressed.len(), 9999);
        assert!(result.is_err());
    }

    #[test]
    fn decompress_empty_data() {
        let original = b"";
        let compressed = zlib_compress(original);
        let result = decompress(&compressed, compressed.len(), 0).unwrap();
        assert_eq!(result, original);
    }
}
