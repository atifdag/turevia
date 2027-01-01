//! Sıkıştırmasız zip: Excel dosyasının kabı.\
//! A zip without compression: the container of an Excel file.

/// Dosyaları adlarıyla tek zip'e koyar.\
/// Puts the files into one zip with their names.
pub(crate) fn zip(files: &[(&str, String)]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for (name, content) in files {
        let start = size(out.len());
        let mut head = Vec::new();
        // Sürüm, UTF-8 adlar, sıkıştırma yok, saat 0, 1 Ocak 1980.
        // The version, UTF-8 names, no compression, time 0, 1 January 1980.
        for part in [20_u16, 0x0800, 0, 0, 0x0021] {
            head.extend(part.to_le_bytes());
        }
        head.extend(checksum(content.as_bytes()).to_le_bytes());
        head.extend(size(content.len()).to_le_bytes());
        head.extend(size(content.len()).to_le_bytes());
        head.extend(count(name.len()));
        head.extend([0; 2]);

        out.extend(b"PK\x03\x04");
        out.extend(&head);
        out.extend(name.bytes());
        out.extend(content.bytes());

        list.extend(b"PK\x01\x02\x14\0");
        list.extend(&head);
        list.extend([0; 10]);
        list.extend(start.to_le_bytes());
        list.extend(name.bytes());
    }
    let start = size(out.len());
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(count(files.len()));
    out.extend(count(files.len()));
    out.extend(size(list.len()).to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0; 2]);
    out
}

fn size(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

fn count(length: usize) -> [u8; 2] {
    u16::try_from(length).unwrap_or(u16::MAX).to_le_bytes()
}

/// Zip'in istediği CRC-32 sağlaması.\
/// The CRC-32 checksum the zip asks for.
fn checksum(bytes: &[u8]) -> u32 {
    let table: [u32; 256] = std::array::from_fn(|at| {
        (0..8).fold(at as u32, |own, _| (own >> 1) ^ (0xedb8_8320 * (own & 1)))
    });
    let step = |sum: u32, byte: &u8| (sum >> 8) ^ table[usize::from(sum as u8 ^ byte)];
    !bytes.iter().fold(!0, step)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: sıkıştırılmış dosyanın sağlama toplamı. Niçin: yanlış toplam dosyanın açılmamasına yol
    /// açar. Nasıl: sonucu herkesçe bilinen dokuz rakam hesaplatılır.
    /// What: the checksum of the zip file. Why: with a wrong sum the file does not open. How: the
    /// sum of nine digits, whose result is publicly known, is worked out.
    #[test]
    fn the_checksum_is_the_known_one() {
        assert_eq!(checksum(b"123456789"), 0xcbf4_3926);
    }
}
