//! A finished map's picture: a colour per class of cell, as an indexed PNG (stored, not compressed).

use std::io;

use crate::canvas::{Canvas, Kind, ROCK, WATER};

/// The colours: the lands 0 to 7 (dirt, sand, grass, snow, swamp, rough, subterranean, lava), water,
/// rock, then the marks'.
const PALETTE: [[u8; 3]; 32] = [
    [183, 150, 110],
    [228, 208, 150],
    [150, 190, 105],
    [236, 240, 244],
    [140, 160, 130],
    [200, 165, 95],
    [170, 160, 165],
    [120, 105, 105],
    [90, 140, 200],
    [20, 20, 20],
    // 10: the obstacles on each of the ten.
    [105, 75, 45],
    [165, 135, 70],
    [45, 95, 40],
    [140, 155, 175],
    [60, 80, 55],
    [130, 95, 40],
    [85, 75, 90],
    [60, 35, 35],
    [40, 70, 120],
    [20, 20, 20],
    // 20: road, river, town, mine, dwelling, monster, treasure, way, building, the entrances.
    [250, 235, 190],
    [60, 200, 225],
    [150, 40, 170],
    [250, 215, 30],
    [70, 90, 220],
    [215, 25, 25],
    [250, 135, 20],
    [20, 220, 190],
    [235, 120, 190],
    [0, 0, 0],
    [255, 255, 255],
    [128, 128, 128],
];
const SHEET: u8 = 30;

/// Pixels by index, `width` a row.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// The map drawn, a cell `scale` pixels wide, its levels side by side.
pub fn draw(map: &Canvas, scale: usize) -> Picture {
    let side = map.side as usize;
    let gap = 6;
    let width = map.levels as usize * (side * scale + gap) - gap;
    let height = side * scale;
    let mut cells: Vec<u8> = map.land.clone();
    let mut dots: Vec<Option<u8>> = vec![None; cells.len()];
    for t in &map.things {
        let on = |d: &[i32; 2]| map.index(t.at[0] + d[0], t.at[1] + d[1], t.z);
        for i in t.body.iter().filter_map(on) {
            cells[i] = match t.kind {
                Kind::Obstacle => 10 + map.land[i].min(ROCK),
                kind => 21 + kind as u8,
            };
        }
        if let Some(i) = t.entrance.as_ref().and_then(on) {
            cells[i] = 21 + t.kind as u8;
            dots[i] = Some(29);
        }
    }
    let mut pixels = vec![SHEET; width * height];
    for (i, &colour) in cells.iter().enumerate() {
        let (z, y, x) = (i / (side * side), i / side % side, i % side);
        let left = z * (side * scale + gap) + x * scale;
        for v in 0..scale {
            for u in 0..scale {
                let inner = (u + v) % 2 == 0;
                pixels[(y * scale + v) * width + left + u] = match (map.road[i], map.river[i]) {
                    (1.., _) if inner => 20,
                    (_, 1..) if inner && map.land[i] != WATER => 21,
                    _ => colour,
                };
            }
        }
        if let (Some(dot), true) = (dots[i], scale >= 5) {
            pixels[(y * scale + scale / 2) * width + left + scale / 2] = dot;
        }
    }
    Picture {
        width,
        height,
        pixels,
    }
}

/// Pictures in a grid of `columns`.
pub fn sheet(pictures: &[Picture], columns: usize) -> Picture {
    let gap = 10;
    let rows: Vec<&[Picture]> = pictures.chunks(columns).collect();
    let row_width = |r: &&[Picture]| r.iter().map(|p| p.width + gap).sum::<usize>();
    let row_height = |r: &[Picture]| r.iter().map(|p| p.height).max().unwrap_or(0) + gap;
    let width = rows.iter().map(row_width).max().unwrap_or(1);
    let height = rows.iter().map(|r| row_height(r)).sum();
    let mut pixels = vec![SHEET; width * height];
    let mut top = 0;
    for row in rows {
        let mut left = 0;
        for p in row {
            for (y, line) in p.pixels.chunks(p.width).enumerate() {
                let at = (top + y) * width + left;
                pixels[at..at + p.width].copy_from_slice(line);
            }
            left += p.width + gap;
        }
        top += row_height(row);
    }
    Picture {
        width,
        height,
        pixels,
    }
}

impl Picture {
    pub fn save(&self, path: &str) -> io::Result<()> {
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut head = Vec::new();
        for n in [self.width, self.height] {
            head.extend((n as u32).to_be_bytes());
        }
        head.extend([8, 3, 0, 0, 0]);
        chunk(&mut out, b"IHDR", &head);
        chunk(&mut out, b"PLTE", PALETTE.as_flattened());
        let raw: Vec<u8> = (self.pixels.chunks(self.width))
            .flat_map(|line| std::iter::once(0).chain(line.iter().copied()))
            .collect();
        let mut data = vec![0x78, 0x01];
        let blocks = raw.chunks(0xFFFF);
        let last = blocks.len() - 1;
        for (k, block) in blocks.enumerate() {
            let n = block.len() as u16;
            data.push(u8::from(k == last));
            data.extend(n.to_le_bytes());
            data.extend((!n).to_le_bytes());
            data.extend(block);
        }
        let (a, b) = (raw.iter()).fold((1u32, 0u32), |(a, b), &v| {
            let a = (a + u32::from(v)) % 65_521;
            (a, (b + a) % 65_521)
        });
        data.extend((b << 16 | a).to_be_bytes());
        chunk(&mut out, b"IDAT", &data);
        chunk(&mut out, b"IEND", &[]);
        std::fs::write(path, out)
    }
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let mut crc = u32::MAX;
    for &byte in kind.iter().chain(data) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = crc >> 1 ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
        out.push(byte);
    }
    out.extend((!crc).to_be_bytes());
}
