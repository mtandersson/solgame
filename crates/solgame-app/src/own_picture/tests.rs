use super::*;

fn file(picture: RgbImage, format: image::ImageOutputFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::from(picture)
        .write_to(&mut bytes, format)
        .unwrap();
    bytes.into_inner()
}

/// Red on the left, blue on the right.
fn halves(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, _| {
        Rgb(if x < width / 2 {
            [220, 0, 0]
        } else {
            [0, 0, 220]
        })
    })
}

/// A JPEG that says how the camera was held, in either byte order.
fn held(orientation: u8, little: bool) -> Vec<u8> {
    let mut exif = b"Exif\0\0".to_vec();
    if little {
        exif.extend(b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0");
        exif.extend([orientation, 0, 0, 0]);
    } else {
        exif.extend(b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01");
        exif.extend([0, orientation, 0, 0]);
    }
    let jpeg = file(halves(60, 40), image::ImageOutputFormat::Jpeg(95));
    let mut bytes = vec![0xff, 0xd8, 0xff, 0xe1, 0, exif.len() as u8 + 2];
    bytes.extend(exif);
    bytes.extend(&jpeg[2..]);
    bytes
}

/// The size and pixels that Solgame would keep.
fn kept(bytes: &[u8], place: Place) -> RgbImage {
    decode(&prepare(bytes, place).unwrap().kept)
        .unwrap()
        .into_rgb8()
}

#[test]
fn copies_are_small_and_upright() {
    let large = file(halves(4000, 2000), image::ImageOutputFormat::Png);
    assert_eq!(kept(&large, Place::Table).dimensions(), (3840, 1920));
    assert_eq!(kept(&large, Place::Back).dimensions(), BACK_SIZE);
    // A long strip is cropped before it grows.
    let strip = file(halves(4000, 10), image::ImageOutputFormat::Png);
    assert_eq!(kept(&strip, Place::Back).dimensions(), BACK_SIZE);
    // A small picture is not blown up.
    let small = file(halves(64, 32), image::ImageOutputFormat::Bmp);
    assert_eq!(kept(&small, Place::Table).dimensions(), (64, 32));

    for little in [false, true] {
        let photo = held(6, little);
        assert_eq!(exif(&photo).and_then(orientation), Some(6));
        let turned = kept(&photo, Place::Table);
        assert_eq!(turned.dimensions(), (40, 60));
        // Turned clockwise, the left side is on top.
        assert!(turned.get_pixel(20, 5).0[0] > 180);
        assert!(turned.get_pixel(20, 55).0[2] > 180);
    }
}

fn packed(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gzip.write_all(bytes).unwrap();
    gzip.finish().unwrap()
}

#[test]
fn drawings_are_kept_and_painted_as_large_as_needed() {
    let svg = br##"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg" width="40" height="20">
        <rect width="20" height="20" fill="#dc0000"/><rect x="20" width="20" height="20" fill="#0000dc"/>
        <image href="/etc/hostname" width="5" height="5"/></svg>"##;
    let table = prepare(svg, Place::Table).unwrap();
    assert_eq!(table.kept, svg);
    assert_eq!(table.pixels.dimensions(), (3840, 1920));
    assert_eq!(table.size, vec2(40., 20.));
    assert_eq!(table.tile.unwrap().dimensions(), (80, 40));
    // The colours meet in a sharp line.
    assert_eq!(table.pixels.get_pixel(1918, 900).0, [220, 0, 0]);
    assert_eq!(table.pixels.get_pixel(1921, 900).0, [0, 0, 220]);
    let back = prepare(&packed(svg), Place::Back).unwrap().pixels;
    assert_eq!(back.dimensions(), BACK_SIZE);
    assert_eq!(back.get_pixel(10, 700).0, [220, 0, 0]);
    assert_eq!(back.get_pixel(950, 700).0, [0, 0, 220]);
}

#[test]
fn pictures_in_a_drawing_have_the_same_limits() {
    let mut png = file(halves(64, 32), image::ImageOutputFormat::Png);
    assert!(fits_in_drawing(&png));
    // Width and height in the first chunk, with its checksum.
    png[16..20].copy_from_slice(&40_000_u32.to_be_bytes());
    let mut crc = flate2::Crc::new();
    crc.update(&png[12..29]);
    png[29..33].copy_from_slice(&crc.sum().to_be_bytes());
    assert!(!fits_in_drawing(&png));
    assert!(fits_in_drawing(b"GIF89a\x10\0\x10\0"));
    assert!(!fits_in_drawing(b"GIF89a\xff\xff\xff\xff"));
    assert!(fits_in_drawing(b"<svg></svg>"));
    assert!(!fits_in_drawing(&packed(b"<svg></svg>")));
}

#[test]
fn words_in_a_drawing_are_painted() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 134"><text x="10" y="90" font-size="80" font-family="Georgia">A</text></svg>"##;
    let back = prepare(svg, Place::Back).unwrap().pixels;
    assert!(back.pixels().any(|pixel| pixel.0 == [0; 3]));
}

#[test]
fn webp_pictures_are_read_and_their_size_is_checked_first() {
    // 2 x 1 pixels, lossless.
    let mut pixels = Vec::new();
    image_webp::WebPEncoder::new(&mut pixels)
        .encode(&[200, 0, 0, 0, 0, 200], 2, 1, image_webp::ColorType::Rgb8)
        .unwrap();
    let picture = decode(&pixels).unwrap().into_rgb8();
    assert_eq!(picture.dimensions(), (2, 1));
    assert_eq!(picture.get_pixel(1, 0).0, [0, 0, 200]);
    // The same file claiming 16384 x 16384 in its VP8L header.
    pixels[21..24].fill(0xff);
    pixels[24] |= 0x0f;
    assert_eq!(decode(&pixels).unwrap_err(), Error::TooLarge);
}

/// Some programs store one colour for every three pixels in a row.
#[test]
fn photos_with_coarse_colours_are_read() {
    let picture = decode(include_bytes!("sampled_3x1.jpg"))
        .unwrap()
        .into_rgb8();
    assert_eq!(picture.dimensions(), (48, 32));
    assert!(picture.get_pixel(20, 1).0[0] > 200);
    assert!(picture.get_pixel(20, 30).0[2] > 200);
}

#[test]
fn see_through_parts_become_white() {
    let clear = RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 0, 0]));
    assert_eq!(
        on_paper(&DynamicImage::from(clear)).get_pixel(3, 3).0,
        [255; 3]
    );
    // No dark edge from the hidden black either.
    let logo = RgbaImage::from_fn(1920, 2680, |x, _| {
        image::Rgba(if x % 4 < 2 { [220, 0, 0, 255] } else { [0; 4] })
    });
    let mut png = Cursor::new(Vec::new());
    DynamicImage::from(logo)
        .write_to(&mut png, image::ImageOutputFormat::Png)
        .unwrap();
    let back = prepare(&png.into_inner(), Place::Back).unwrap().pixels;
    assert!(back.pixels().all(|pixel| pixel.0[0] >= 219));
}

#[test]
fn files_that_are_no_use_are_refused_with_a_reason() {
    let refused = |bytes: &[u8]| prepare(bytes, Place::Table).err().unwrap();
    assert_eq!(refused(b""), Error::NotAPicture);
    assert_eq!(refused(b"just some words"), Error::NotAPicture);
    let good = file(halves(64, 64), image::ImageOutputFormat::Png);
    assert_eq!(refused(&good[..good.len() / 2]), Error::Damaged);
    let photo = file(halves(64, 64), image::ImageOutputFormat::Jpeg(95));
    assert_eq!(refused(&photo[..photo.len() * 3 / 4]), Error::Damaged);
    assert_eq!(refused(b"<svg><g></svg>"), Error::Damaged);
    assert_eq!(refused(&[0x1f, 0x8b, 1, 2, 3]), Error::Damaged);
    // A small file that unpacks to a very large one.
    assert_eq!(refused(&packed(&vec![b' '; MAX_SVG + 1])), Error::TooLarge);
    // A tiny file that claims to be 60,000 pixels wide.
    let mut bomb = file(halves(4, 4), image::ImageOutputFormat::Bmp);
    bomb[18..22].copy_from_slice(&60_000_u32.to_le_bytes());
    assert_eq!(refused(&bomb), Error::TooLarge);
    // Cut off in odd places, the camera data does no harm.
    let jpeg = held(6, false);
    for end in 0..60 {
        exif(&jpeg[..end]).and_then(orientation);
    }
}

#[test]
fn light_pictures_start_with_more_shade() {
    let grey = |v| fitting_shade(&RgbImage::from_pixel(4, 4, Rgb([v; 3])));
    assert_eq!([grey(30), grey(130), grey(255)], [0, 20, 60]);
}

#[test]
fn a_back_has_round_corners_and_a_white_edge() {
    let back = card(&RgbImage::from_pixel(48, 67, Rgb([200, 0, 0])));
    let side = BACK_TEXTURE;
    assert_eq!(back.get_pixel(0, 0).0[3], 0);
    assert_eq!(back.get_pixel(side / 2, 8).0, [250, 250, 250, 255]);
    assert_eq!(back.get_pixel(side / 2, side / 2).0, [200, 0, 0, 255]);
}

#[test]
fn every_fit_stays_on_the_table_and_keeps_the_shape() {
    let table = Rect::new(10., 20., 1000., 700.);
    for size in [vec2(640., 480.), vec2(300., 2560.), vec2(3., 1.)] {
        for fit in Fit::ALL {
            let pieces = layout(table, size, fit);
            assert!((1..=1200).contains(&pieces.len()), "{size} {fit:?}");
            let mut covered = 0.;
            for (at, part) in pieces {
                assert!(at.x >= 9.99 && at.right() <= 1010.01);
                assert!(at.y >= 19.99 && at.bottom() <= 720.01);
                assert!(part.x >= -0.01 && part.right() <= size.x + 0.01);
                assert!(part.y >= -0.01 && part.bottom() <= size.y + 0.01);
                covered += at.w * at.h;
                if fit != Fit::Tiles {
                    assert!((at.w / at.h - part.w / part.h).abs() < 0.01 * at.w / at.h);
                }
            }
            assert!(fit == Fit::Whole || (covered / 700_000. - 1.).abs() < 0.001);
        }
    }
}
