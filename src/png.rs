//! Minimal PNG reader (8-bit RGB/RGBA, non-interlaced) with a built-in
//! DEFLATE decoder.  Keeps the binary dependency-free.

pub struct Image {
    pub w: i32,
    pub h: i32,
    /// premultiplied BGRA, top-down
    pub px: Vec<u32>,
}

struct Bits<'a> {
    d: &'a [u8],
    p: usize,
    buf: u32,
    cnt: u32,
}

impl<'a> Bits<'a> {
    fn new(d: &'a [u8]) -> Self {
        Bits { d, p: 0, buf: 0, cnt: 0 }
    }
    fn bit(&mut self) -> u32 {
        if self.cnt == 0 {
            self.buf = if self.p < self.d.len() { self.d[self.p] as u32 } else { 0 };
            self.p += 1;
            self.cnt = 8;
        }
        let b = self.buf & 1;
        self.buf >>= 1;
        self.cnt -= 1;
        b
    }
    fn get(&mut self, n: u32) -> u32 {
        let mut v = 0;
        for i in 0..n {
            v |= self.bit() << i;
        }
        v
    }
    fn align(&mut self) {
        self.cnt = 0;
    }
}

struct Huff {
    count: [u16; 16],
    symbol: Vec<u16>,
}

impl Huff {
    fn new(lens: &[u8]) -> Option<Huff> {
        let mut count = [0u16; 16];
        for &l in lens {
            count[l as usize] += 1;
        }
        let mut left: i32 = 1;
        for len in 1..16 {
            left <<= 1;
            left -= count[len] as i32;
            if left < 0 {
                return None;
            }
        }
        let mut offs = [0u16; 16];
        for len in 1..15 {
            offs[len + 1] = offs[len] + count[len];
        }
        let mut symbol = vec![0u16; lens.len()];
        for (sym, &l) in lens.iter().enumerate() {
            if l != 0 {
                symbol[offs[l as usize] as usize] = sym as u16;
                offs[l as usize] += 1;
            }
        }
        Some(Huff { count, symbol })
    }
    fn decode(&self, br: &mut Bits) -> i32 {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..16 {
            code |= br.bit() as i32;
            let c = self.count[len] as i32;
            if code - c < first {
                return self.symbol[(index + (code - first)) as usize] as i32;
            }
            index += c;
            first += c;
            first <<= 1;
            code <<= 1;
        }
        -1
    }
}

const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEXT: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DEXT: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn codes(br: &mut Bits, out: &mut Vec<u8>, lit: &Huff, dist: &Huff) -> bool {
    loop {
        let s = lit.decode(br);
        if s < 0 {
            return false;
        }
        if s < 256 {
            out.push(s as u8);
        } else if s == 256 {
            return true;
        } else {
            let s = (s - 257) as usize;
            if s >= 29 {
                return false;
            }
            let len = LBASE[s] as usize + br.get(LEXT[s] as u32) as usize;
            let ds = dist.decode(br);
            if ds < 0 || ds >= 30 {
                return false;
            }
            let d = DBASE[ds as usize] as usize + br.get(DEXT[ds as usize] as u32) as usize;
            if d > out.len() {
                return false;
            }
            let start = out.len() - d;
            for i in 0..len {
                let b = out[start + i];
                out.push(b);
            }
        }
    }
}

fn inflate(src: &[u8], out: &mut Vec<u8>, hint: usize) -> bool {
    out.reserve(hint);
    // zlib header
    if src.len() < 2 {
        return false;
    }
    let cmf = src[0];
    let flg = src[1];
    if cmf & 0x0F != 8 || ((cmf as u16) << 8 | flg as u16) % 31 != 0 {
        return false;
    }
    let mut br = Bits::new(&src[2..]);
    loop {
        let last = br.bit();
        let ty = br.get(2);
        match ty {
            0 => {
                br.align();
                let p = br.p;
                if p + 4 > br.d.len() {
                    return false;
                }
                let len = br.d[p] as usize | (br.d[p + 1] as usize) << 8;
                for i in 0..len {
                    out.push(br.d[p + 4 + i]);
                }
                br.p = p + 4 + len;
                br.cnt = 0;
            }
            1 => {
                let mut l = [0u8; 288];
                for (i, v) in l.iter_mut().enumerate() {
                    *v = if i < 144 {
                        8
                    } else if i < 256 {
                        9
                    } else if i < 280 {
                        7
                    } else {
                        8
                    };
                }
                let lit = Huff::new(&l).unwrap();
                let dl = [5u8; 30];
                let dist = Huff::new(&dl).unwrap();
                if !codes(&mut br, out, &lit, &dist) {
                    return false;
                }
            }
            2 => {
                let nlen = br.get(5) as usize + 257;
                let ndist = br.get(5) as usize + 1;
                let ncode = br.get(4) as usize + 4;
                const ORDER: [usize; 19] = [
                    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
                ];
                let mut cl = [0u8; 19];
                for i in 0..ncode {
                    cl[ORDER[i]] = br.get(3) as u8;
                }
                let clh = match Huff::new(&cl) {
                    Some(h) => h,
                    None => return false,
                };
                let mut lens = vec![0u8; nlen + ndist];
                let mut i = 0;
                while i < nlen + ndist {
                    let s = clh.decode(&mut br);
                    if s < 0 {
                        return false;
                    }
                    match s {
                        0..=15 => {
                            lens[i] = s as u8;
                            i += 1;
                        }
                        16 => {
                            if i == 0 {
                                return false;
                            }
                            let prev = lens[i - 1];
                            let n = 3 + br.get(2) as usize;
                            for _ in 0..n {
                                if i >= lens.len() {
                                    return false;
                                }
                                lens[i] = prev;
                                i += 1;
                            }
                        }
                        17 => {
                            let n = 3 + br.get(3) as usize;
                            i += n;
                        }
                        _ => {
                            let n = 11 + br.get(7) as usize;
                            i += n;
                        }
                    }
                }
                if i > nlen + ndist {
                    return false;
                }
                let lit = match Huff::new(&lens[..nlen]) {
                    Some(h) => h,
                    None => return false,
                };
                let dist = match Huff::new(&lens[nlen..]) {
                    Some(h) => h,
                    None => return false,
                };
                if !codes(&mut br, out, &lit, &dist) {
                    return false;
                }
            }
            _ => return false,
        }
        if last == 1 {
            return true;
        }
    }
}

fn be32(d: &[u8]) -> u32 {
    (d[0] as u32) << 24 | (d[1] as u32) << 16 | (d[2] as u32) << 8 | d[3] as u32
}

pub fn decode(png: &[u8]) -> Option<Image> {
    if png.len() < 8 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let mut p = 8;
    let mut w = 0i32;
    let mut h = 0i32;
    let mut depth = 0u8;
    let mut ctype = 0u8;
    let mut idat = Vec::new();
    while p + 8 <= png.len() {
        let len = be32(&png[p..]) as usize;
        let typ = &png[p + 4..p + 8];
        let body = &png[p + 8..(p + 8 + len).min(png.len())];
        match typ {
            b"IHDR" => {
                w = be32(body) as i32;
                h = be32(&body[4..]) as i32;
                depth = body[8];
                ctype = body[9];
                if body[12] != 0 {
                    return None; // interlaced unsupported
                }
            }
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        p += 12 + len;
    }
    if depth != 8 || (ctype != 6 && ctype != 2) || w <= 0 || h <= 0 || w > 4096 || h > 4096 {
        return None;
    }
    let bpp = if ctype == 6 { 4 } else { 3 };
    let stride = w as usize * bpp;
    let mut raw = Vec::new();
    if !inflate(&idat, &mut raw, stride * h as usize + h as usize) {
        return None;
    }
    if raw.len() < (stride + 1) * h as usize {
        return None;
    }
    let mut img = Vec::with_capacity(stride * h as usize);
    for y in 0..h as usize {
        let ft = raw[y * (stride + 1)];
        let line = &raw[y * (stride + 1) + 1..y * (stride + 1) + 1 + stride];
        let start = img.len() - if y > 0 { stride } else { 0 };
        for x in 0..stride {
            let a = if x >= bpp { img[img.len() - bpp] as i32 } else { 0 };
            let b = if y > 0 { img[start + x] as i32 } else { 0 };
            let c = if y > 0 && x >= bpp { img[start + x - bpp] as i32 } else { 0 };
            let v = line[x] as i32;
            let val = match ft {
                0 => v,
                1 => v + a,
                2 => v + b,
                3 => v + (a + b) / 2,
                4 => {
                    let pp = a + b - c;
                    let pa = (pp - a).abs();
                    let pb = (pp - b).abs();
                    let pc = (pp - c).abs();
                    if pa <= pb && pa <= pc {
                        v + a
                    } else if pb <= pc {
                        v + b
                    } else {
                        v + c
                    }
                }
                _ => v,
            };
            img.push((val & 0xFF) as u8);
        }
    }
    let mut px = Vec::with_capacity(w as usize * h as usize);
    for i in 0..(w as usize * h as usize) {
        let (r, g, b, a) = if bpp == 4 {
            (img[i * 4], img[i * 4 + 1], img[i * 4 + 2], img[i * 4 + 3])
        } else {
            (img[i * 3], img[i * 3 + 1], img[i * 3 + 2], 255)
        };
        let a = a as u32;
        let pr = (r as u32 * a + 127) / 255;
        let pg = (g as u32 * a + 127) / 255;
        let pb = (b as u32 * a + 127) / 255;
        px.push((a << 24) | (pr << 16) | (pg << 8) | pb);
    }
    Some(Image { w, h, px })
}
/// Debug helper: return the raw (still filtered) scanline data.
pub fn debug_raw(png: &[u8]) -> Option<Vec<u8>> {
    let mut p = 8;
    let mut idat = Vec::new();
    while p + 8 <= png.len() {
        let len = be32(&png[p..]) as usize;
        let typ = &png[p + 4..p + 8];
        let body = &png[p + 8..(p + 8 + len).min(png.len())];
        if typ == b"IDAT" { idat.extend_from_slice(body); }
        if typ == b"IEND" { break; }
        p += 12 + len;
    }
    let mut raw = Vec::new();
    if inflate(&idat, &mut raw, 1024) { Some(raw) } else { None }
}
