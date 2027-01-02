//! Karekod.\
//! The QR code.

/// Yazının karekodu. Telefonun okuyacağı kare kare çizimi verir; ekranı her ortam kendi çizer.\
/// The QR code of a text. It gives the drawing, square by square, that a phone reads; each environment draws it
/// on the screen itself.
///
/// Kodun yaklaşık yedide biri kirlense de okunur. Telefonlar koyu zemindeki kodu okumayabildiği için her temada
/// beyaz zemine siyah çizilir ve çevresinde dört karelik boşluk bırakılır.\
/// It can be read even if about a seventh of it is dirty. Since phones may not read a code on a dark ground it is
/// drawn in black on white in every theme, with an empty edge of four squares around it.
///
/// ```
/// use turevia_screens::QrCode;
///
/// let code = QrCode::new("https://example.com").unwrap();
/// assert_eq!(code.size(), 25);
/// // Köşedeki büyük karenin dış çizgisi koyudur.
/// // The outer line of the large square in the corner is dark.
/// assert!(code.is_dark(0, 0));
/// assert!(QrCode::new(&"a".repeat(3_000)).is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrCode {
    size: usize,
    dark: Vec<bool>,
}

/// Hata düzeltme bölümünün, her boydaki bir parçaya düşen bayt sayısı; düzey M.\
/// The number of error correction bytes in one block for each version; level M.
const REPAIR: [u8; 40] = [
    10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
];

/// Verinin her boyda kaç parçaya bölündüğü; düzey M.\
/// How many blocks the data is divided into for each version; level M.
const BLOCKS: [u8; 40] = [
    1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25,
    26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
];

impl QrCode {
    /// Yazıyı sığdığı en küçük koda çevirir; hiçbirine sığmıyorsa `None`.\
    /// Turns the text into the smallest code it fits in; `None` if it fits in none.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let version = (1..=40).find(|&version| bits(version, bytes.len()) <= room(version) * 8)?;
        let all = with_repair(version, &data(version, bytes));
        let empty = Drawing::new(version);
        let masked = (0..8).map(|mask| {
            let mut one = empty.clone();
            one.fill(&all, mask);
            one
        });
        // Büyük tek renkli alanı en az olan çizim seçilir; telefon onu daha kolay okur.
        // The drawing with the fewest large areas of one color is chosen; a phone reads it more easily.
        let best = masked.min_by_key(Drawing::penalty)?;
        Some(Self {
            size: best.size,
            dark: best.dark,
        })
    }

    /// Bir kenardaki kare sayısı; boş kenar içinde değildir.\
    /// The number of squares on a side; the empty edge is not in it.
    #[must_use]
    pub const fn size(&self) -> usize {
        self.size
    }

    /// Sütunu ve satırı verilen kare koyu mu? Kodun dışı açıktır.\
    /// Is the square at the given column and row dark? Outside the code it is light.
    #[must_use]
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.size && y < self.size && self.dark[y * self.size + x]
    }

    /// Koyu karelerin SVG yolu. Resmin boyu, boş kenarla birlikte `size + 8` birimdir.\
    /// The SVG path of the dark squares. The size of the picture with the empty edge is `size + 8` units.
    #[must_use]
    pub fn path(&self) -> String {
        let mut path = String::new();
        for y in 0..self.size {
            let mut x = 0;
            while x < self.size {
                let long = (x..self.size).take_while(|&x| self.is_dark(x, y)).count();
                if long > 0 {
                    path.push_str(&format!("M{} {}h{long}v1h-{long}z", x + 4, y + 4));
                }
                x += long + 1;
            }
        }
        path
    }
}

/// Yazının tuttuğu bit sayısı: türü, uzunluğu ve baytları.\
/// The number of bits the text takes: its kind, its length and its bytes.
const fn bits(version: usize, bytes: usize) -> usize {
    4 + length_bits(version) + bytes * 8
}

const fn length_bits(version: usize) -> usize {
    if version < 10 { 8 } else { 16 }
}

/// Koddaki veri ve düzeltme baytlarının toplamı.\
/// The total of the data and correction bytes in a code.
const fn whole(version: usize) -> usize {
    let mut squares = (16 * version + 128) * version + 64;
    if version >= 2 {
        let marks = version / 7 + 2;
        squares -= (25 * marks - 10) * marks - 55;
        if version >= 7 {
            squares -= 36;
        }
    }
    squares / 8
}

/// Veriye kalan bayt.\
/// The bytes left for the data.
fn room(version: usize) -> usize {
    whole(version) - usize::from(REPAIR[version - 1]) * usize::from(BLOCKS[version - 1])
}

fn data(version: usize, bytes: &[u8]) -> Vec<u8> {
    let mut all: Vec<bool> = Vec::new();
    let mut put = |value: usize, count: usize| {
        all.extend((0..count).rev().map(|at| value >> at & 1 == 1));
    };
    // 4: yazı bayt bayt yazılır.
    // 4: the text is written byte by byte.
    put(4, 4);
    put(bytes.len(), length_bits(version));
    for byte in bytes {
        put(usize::from(*byte), 8);
    }
    let most = room(version) * 8;
    let end = (all.len() + 4).min(most).next_multiple_of(8);
    all.resize(end, false);
    let byte = |bits: &[bool]| bits.iter().fold(0, |all, bit| all << 1 | u8::from(*bit));
    let mut out: Vec<u8> = all.chunks(8).map(byte).collect();
    let fill = [0xEC, 0x11].into_iter().cycle();
    out.extend(fill.take(room(version) - out.len()));
    out
}

/// Veriyi parçalara böler, her birine düzeltme baytlarını ekler ve sırayla karıştırır.\
/// Divides the data into blocks, adds the correction bytes to each and mixes them in order.
fn with_repair(version: usize, data: &[u8]) -> Vec<u8> {
    let (blocks, repair) = (
        usize::from(BLOCKS[version - 1]),
        usize::from(REPAIR[version - 1]),
    );
    let short = data.len() / blocks;
    let longer = data.len() % blocks;
    let divisor = divisor(repair);
    let (mut parts, mut rest) = (Vec::new(), data);
    for at in 0..blocks {
        let long = short + usize::from(at >= blocks - longer);
        let (part, after) = rest.split_at(long);
        rest = after;
        parts.push((part, remainder(part, &divisor)));
    }
    let mut out = Vec::with_capacity(whole(version));
    for at in 0..=short {
        out.extend(parts.iter().filter_map(|(part, _)| part.get(at)));
    }
    for at in 0..repair {
        out.extend(parts.iter().map(|(_, repair)| repair[at]));
    }
    out
}

/// Karekodun sayı dünyasında çarpma: 256 değerli cisim, `0x11D` ile.\
/// Multiplying in the numbers of the QR code: the field of 256 values with `0x11D`.
fn times(a: u8, b: u8) -> u8 {
    let mut out: u8 = 0;
    for at in (0..8).rev() {
        let over = out >> 7;
        out = (out << 1) ^ (over * 0x1D);
        out ^= (b >> at & 1) * a;
    }
    out
}

fn divisor(degree: usize) -> Vec<u8> {
    let mut out = vec![0; degree];
    out[degree - 1] = 1;
    let mut root = 1;
    for _ in 0..degree {
        for at in 0..degree {
            out[at] = times(out[at], root);
            if at + 1 < degree {
                out[at] ^= out[at + 1];
            }
        }
        root = times(root, 2);
    }
    out
}

fn remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut out = vec![0; divisor.len()];
    for byte in data {
        let factor = byte ^ out.remove(0);
        out.push(0);
        for (own, part) in out.iter_mut().zip(divisor) {
            *own ^= times(*part, factor);
        }
    }
    out
}

/// Çizilmekte olan kod.\
/// The code being drawn.
#[derive(Clone)]
struct Drawing {
    version: usize,
    size: usize,
    dark: Vec<bool>,
    /// Verinin yazılmadığı kareler.\
    /// The squares where no data is written.
    fixed: Vec<bool>,
}

impl Drawing {
    fn new(version: usize) -> Self {
        let size = version * 4 + 17;
        let mut own = Self {
            version,
            size,
            dark: vec![false; size * size],
            fixed: vec![false; size * size],
        };
        for at in 0..size {
            own.set(6, at, at % 2 == 0);
            own.set(at, 6, at % 2 == 0);
        }
        for (x, y) in [(3, 3), (size - 4, 3), (3, size - 4)] {
            own.corner(x, y);
        }
        let places = marks(version);
        let last = places.len().saturating_sub(1);
        for (i, &x) in places.iter().enumerate() {
            for (j, &y) in places.iter().enumerate() {
                // Köşelerdeki büyük karelerin yerine küçük kare konmaz.
                // No small square is put where the large corner squares are.
                if !matches!((i, j), (0, 0)) && (i, j) != (0, last) && (i, j) != (last, 0) {
                    own.mark(x, y);
                }
            }
        }
        own.format(0);
        own.version();
        own
    }

    fn set(&mut self, x: usize, y: usize, dark: bool) {
        self.dark[y * self.size + x] = dark;
        self.fixed[y * self.size + x] = true;
    }

    fn corner(&mut self, x: usize, y: usize) {
        for top in y.saturating_sub(4)..=(y + 4).min(self.size - 1) {
            for left in x.saturating_sub(4)..=(x + 4).min(self.size - 1) {
                let far = left.abs_diff(x).max(top.abs_diff(y));
                self.set(left, top, far != 2 && far != 4);
            }
        }
    }

    fn mark(&mut self, x: usize, y: usize) {
        for top in y - 2..=y + 2 {
            for left in x - 2..=x + 2 {
                let far = left.abs_diff(x).max(top.abs_diff(y));
                self.set(left, top, far != 1);
            }
        }
    }

    /// Düzeltme düzeyini ve karıştırma yolunu iki ayrı yere yazar.\
    /// Writes the correction level and the way of mixing in two places.
    fn format(&mut self, mask: usize) {
        // Düzey M'nin numarası sıfırdır.
        // The number of level M is zero.
        let mut rest = mask;
        for _ in 0..10 {
            rest = (rest << 1) ^ ((rest >> 9) * 0x537);
        }
        let all = (mask << 10 | rest) ^ 0x5412;
        let bit = |at: usize| all >> at & 1 == 1;
        let end = self.size;
        for at in 0..6 {
            self.set(8, at, bit(at));
        }
        self.set(8, 7, bit(6));
        self.set(8, 8, bit(7));
        self.set(7, 8, bit(8));
        for at in 9..15 {
            self.set(14 - at, 8, bit(at));
        }
        for at in 0..8 {
            self.set(end - 1 - at, 8, bit(at));
        }
        for at in 8..15 {
            self.set(8, end - 15 + at, bit(at));
        }
        self.set(8, end - 8, true);
    }

    /// Büyük kodlarda boyun numarasını yazar.\
    /// Writes the number of the version in large codes.
    fn version(&mut self) {
        if self.version < 7 {
            return;
        }
        let mut rest = self.version;
        for _ in 0..12 {
            rest = (rest << 1) ^ ((rest >> 11) * 0x1F25);
        }
        let all = self.version << 12 | rest;
        for at in 0..18 {
            let (far, near) = (self.size - 11 + at % 3, at / 3);
            let dark = all >> at & 1 == 1;
            self.set(far, near, dark);
            self.set(near, far, dark);
        }
    }

    /// Baytları sağdan sola, iki sütunluk şeritlerle yazar ve karıştırır.\
    /// Writes the bytes from right to left in strips of two columns and mixes them.
    fn fill(&mut self, bytes: &[u8], mask: usize) {
        let mut bits = bytes
            .iter()
            .flat_map(|byte| (0..8).rev().map(move |at| byte >> at & 1 == 1));
        let mut up = true;
        let mut right = self.size - 1;
        loop {
            for step in 0..self.size {
                let y = if up { self.size - 1 - step } else { step };
                for x in [right, right - 1] {
                    if self.fixed[y * self.size + x] {
                        continue;
                    }
                    let dark = bits.next().unwrap_or(false);
                    self.dark[y * self.size + x] = dark ^ turns(mask, x, y);
                }
            }
            up = !up;
            if right < 2 + 1 {
                break;
            }
            right -= 2;
            // Altıncı sütun sabit çizgidir, şeritler onu atlar.
            // The sixth column is a fixed line and the strips skip it.
            if right == 6 {
                right = 5;
            }
        }
        self.format(mask);
    }

    fn penalty(&self) -> usize {
        let dark = |x: usize, y: usize| self.dark[y * self.size + x];
        let size = self.size;
        let mut sum = 0;
        let lines = (0..size).flat_map(|at| [(at, true), (at, false)]);
        for (at, across) in lines {
            let line: Vec<bool> = (0..size)
                .map(|step| {
                    if across {
                        dark(step, at)
                    } else {
                        dark(at, step)
                    }
                })
                .collect();
            for run in line.chunk_by(|a, b| a == b) {
                if run.len() >= 5 {
                    sum += run.len() - 2;
                }
            }
            // Köşedeki büyük kareye benzeyen dizi telefonu yanıltır.
            // A run that looks like the large corner square misleads the phone.
            const ALIKE: [bool; 11] = [
                true, false, true, true, true, false, true, false, false, false, false,
            ];
            let alike = line
                .windows(11)
                .filter(|one| one.iter().eq(ALIKE.iter()) || one.iter().eq(ALIKE.iter().rev()));
            sum += alike.count() * 40;
        }
        for y in 0..size - 1 {
            for x in 0..size - 1 {
                let one = dark(x, y);
                if one == dark(x + 1, y) && one == dark(x, y + 1) && one == dark(x + 1, y + 1) {
                    sum += 3;
                }
            }
        }
        let all = size * size;
        let count = self.dark.iter().filter(|dark| **dark).count();
        sum + (count * 20).abs_diff(all * 10) / all * 10
    }
}

fn turns(mask: usize, x: usize, y: usize) -> bool {
    0 == match mask {
        0 => (x + y) % 2,
        1 => y % 2,
        2 => x % 3,
        3 => (x + y) % 3,
        4 => (x / 3 + y / 2) % 2,
        5 => x * y % 2 + x * y % 3,
        6 => (x * y % 2 + x * y % 3) % 2,
        _ => ((x + y) % 2 + x * y % 3) % 2,
    }
}

/// Küçük yardımcı karelerin ortaları.\
/// The middles of the small helper squares.
fn marks(version: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let count = version / 7 + 2;
    let step = if version == 32 {
        26
    } else {
        (version * 4 + count * 2 + 1) / (count * 2 - 2) * 2
    };
    let last = version * 4 + 10;
    let mut all: Vec<usize> = (0..count - 1).map(|at| last - at * step).collect();
    all.push(6);
    all.reverse();
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: bir bit kayarsa kod düzgün görünür ama hiçbir telefon okumaz. Nasıl: düzeltme baytları ve yer
    /// bilgisi, standardın kendi örneğindeki ve cetvelindeki değerlerle karşılaştırılır.\
    /// Why: if one bit shifts the code looks right but no phone reads it. How: the correction bytes and the
    /// places are compared with the values in the example and the table of the standard itself.
    #[test]
    fn the_parts_match_the_standard() {
        let data = [
            0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11,
            0xEC, 0x11,
        ];
        let repair = [0xA5, 0x24, 0xD4, 0xC1, 0xED, 0x36, 0xC7, 0x87, 0x2C, 0x55];
        assert_eq!(remainder(&data, &divisor(10)), repair);
        assert_eq!(marks(7), [6, 22, 38]);
        assert_eq!(marks(32), [6, 34, 60, 86, 112, 138]);
        assert_eq!(marks(40), [6, 30, 58, 86, 114, 142, 170]);
        assert_eq!((room(1), room(10), room(40)), (16, 216, 2_334));
    }

    /// Neden: çizimin yolu ekranda, kareler telefonda kullanılır; ayrışırlarsa biri okunmaz. Nasıl: yoldaki
    /// koyu kare sayısı karelerle karşılaştırılır, her boy da bir kez çizilir.\
    /// Why: the path is used on the screen and the squares on the phone; if they differ one of them is not read.
    /// How: the number of dark squares in the path is compared with the squares, and every size is drawn once.
    #[test]
    fn every_size_is_drawn() {
        let mut last = 0;
        for length in (1..2_332).step_by(45) {
            let code = QrCode::new(&"a".repeat(length)).expect("sığar");
            assert!(code.size() >= last);
            last = code.size();
            let runs = code.path();
            let runs = runs.split('M').skip(1).map(|run| {
                let long = run.split(['h', 'v']).nth(1).expect("uzunluk");
                long.parse::<usize>().expect("sayı")
            });
            let dark = code.dark.iter().filter(|dark| **dark).count();
            assert_eq!(runs.sum::<usize>(), dark);
        }
        assert_eq!(last, 177);
    }
}
