/// Decode a PCX image. Handles both 8-bit paletted (1 plane) and
/// 24-bit RGB (3 planes) formats used in MM6.
pub fn decode(data: &[u8]) -> Option<image::DynamicImage> {
    if data.len() < 128 {
        return None;
    }
    let encoding = data[2];
    let bpp = data[3];
    let x_min = u16::from_le_bytes([data[4], data[5]]) as u32;
    let y_min = u16::from_le_bytes([data[6], data[7]]) as u32;
    let x_max = u16::from_le_bytes([data[8], data[9]]) as u32;
    let y_max = u16::from_le_bytes([data[10], data[11]]) as u32;
    let width = x_max.checked_sub(x_min)? + 1;
    let height = y_max.checked_sub(y_min)? + 1;
    let n_planes = data[65] as usize;
    let bytes_per_line = u16::from_le_bytes([data[66], data[67]]) as usize;

    if bpp != 8 || encoding != 1 || !matches!(n_planes, 1 | 3) || bytes_per_line < width as usize {
        return None;
    }

    // Decode RLE scanlines
    let scanline_len = bytes_per_line * n_planes;
    let total = scanline_len * height as usize;
    if total > (data.len() - 128).saturating_mul(63) || total > 128 * 1024 * 1024 {
        return None;
    }
    let mut pixels = Vec::with_capacity(total);
    let mut i = 128;
    while pixels.len() < total && i < data.len() {
        let byte = data[i];
        i += 1;
        if byte >= 0xC0 {
            let count = (byte & 0x3F) as usize;
            let value = *data.get(i)?;
            i += 1;
            pixels.extend(std::iter::repeat_n(value, count));
        } else {
            pixels.push(byte);
        }
    }

    if pixels.len() != total {
        return None;
    }
    let mut img = image::RgbaImage::new(width, height);

    if n_planes == 3 {
        // 24-bit RGB: each scanline has R plane, then G plane, then B plane
        for y in 0..height as usize {
            let line = &pixels[y * scanline_len..];
            for x in 0..width as usize {
                let r = line.get(x).copied().unwrap_or(0);
                let g = line.get(bytes_per_line + x).copied().unwrap_or(0);
                let b = line.get(bytes_per_line * 2 + x).copied().unwrap_or(0);
                img.put_pixel(x as u32, y as u32, image::Rgba([r, g, b, 255]));
            }
        }
    } else {
        // 8-bit paletted: palette at end of file (0x0C marker + 768 bytes)
        let pal_off = data.len().saturating_sub(769);
        let palette = if data.len() >= 769 && data[pal_off] == 0x0C {
            &data[pal_off + 1..]
        } else {
            &data[16..16 + 48]
        };
        for y in 0..height as usize {
            for x in 0..width as usize {
                let idx = pixels.get(y * bytes_per_line + x).copied().unwrap_or(0) as usize;
                let r = palette.get(idx * 3).copied().unwrap_or(0);
                let g = palette.get(idx * 3 + 1).copied().unwrap_or(0);
                let b = palette.get(idx * 3 + 2).copied().unwrap_or(0);
                img.put_pixel(x as u32, y as u32, image::Rgba([r, g, b, 255]));
            }
        }
    }
    Some(image::DynamicImage::ImageRgba8(img))
}

#[test]
fn preview_roundtrip_handles_runs_escape_bytes_and_truncation() {
    let image = image::RgbImage::from_fn(150, 112, |x, y| image::Rgb([255, y as u8, (x + 150) as u8]));
    let bytes = encode_preview(&image).unwrap();
    assert_eq!(decode(&bytes).unwrap().to_rgb8(), image);
    assert!(decode(&bytes[..bytes.len() - 1]).is_none());
    let mut invalid = bytes;
    invalid[4] = 200;
    assert!(decode(&invalid).is_none());
}

/// MM6 saves use 150 by 112 pixels, with three separately encoded color planes.
pub fn encode_preview(image: &image::RgbImage) -> Option<Vec<u8>> {
    if image.dimensions() != (150, 112) {
        return None;
    }
    let mut bytes = vec![0; 128];
    bytes[..4].copy_from_slice(&[10, 5, 1, 8]);
    bytes[8..12].copy_from_slice(&[149, 0, 111, 0]);
    bytes[12..16].copy_from_slice(&[75, 0, 75, 0]);
    bytes[65..70].copy_from_slice(&[3, 150, 0, 1, 0]);
    for row in image.rows() {
        for channel in 0..3 {
            let mut plane = row.clone().map(|pixel| pixel[channel]).peekable();
            while let Some(value) = plane.next() {
                let mut count = 1;
                while count < 63 && plane.peek() == Some(&value) {
                    plane.next();
                    count += 1;
                }
                if count > 1 || value >= 0xc0 {
                    bytes.push(0xc0 | count);
                }
                bytes.push(value);
            }
        }
    }
    Some(bytes)
}
