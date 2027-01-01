//! Panodaki hücreler: sütunlar sekmeyle, satırlar satır sonuyla ayrılır.\
//! The cells in the clipboard: columns are separated by a tab and rows by a line end.

/// Panodaki yazının satırları ve hücreleri.\
/// The rows and the cells of the text in the clipboard.
pub(crate) fn clip(text: &str) -> Vec<Vec<String>> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut rest = text.strip_suffix('\n').unwrap_or(&text);
    let mut rows = vec![Vec::new()];
    loop {
        let (cell, after) = quoted(rest).unwrap_or_else(|| {
            let (cell, after) = rest.split_at(rest.find(['\t', '\n']).unwrap_or(rest.len()));
            (cell.to_owned(), after)
        });
        if let Some(row) = rows.last_mut() {
            row.push(cell);
        }
        let mut letters = after.chars();
        match letters.next() {
            None => return rows,
            Some('\n') => rows.push(Vec::new()),
            Some(_) => {}
        }
        rest = letters.as_str();
    }
}

/// Tırnak içindeki hücre ve kalan yazı. Hücreler tek satırdır; içteki satır sonu boşluk olur.
/// Tırnak hücrenin sonunda kapanmıyorsa hücrenin kendi yazısıdır.\
/// A cell in quotes and the remaining text. Cells have one line; a line end inside becomes a space.
/// If the quote does not close at the end of the cell, it is part of its text.
fn quoted(text: &str) -> Option<(String, &str)> {
    let mut rest = text.strip_prefix('"')?;
    let mut cell = String::new();
    loop {
        let (part, after) = rest.split_once('"')?;
        cell.push_str(part);
        rest = after;
        match after.strip_prefix('"') {
            Some(after) => rest = after,
            None if after.is_empty() || after.starts_with(['\t', '\n']) => break,
            None => return None,
        }
        cell.push('"');
    }
    Some((cell.replace(['\t', '\n'], " "), rest))
}

/// Hücreyi panoya hazırlar: komşu hücrelere taşacak yazı tırnağa alınır.\
/// Prepares a cell for the clipboard: a text that would spill into the next cells is quoted.
pub(crate) fn quote(cell: &str) -> String {
    if cell.starts_with('"') || cell.contains(['\t', '\n', '\r']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: panoya yazılan hücrelerin aynen geri okunması. Niçin: hücredeki sekme veya tırnak
    /// satırı kaydırır, değerler yanlış sütuna düşer. Nasıl: tırnaklı, sekmeli ve boş hücreler
    /// yazılıp okunur; kapanmayan tırnak da denenir.
    /// What: cells written to the clipboard are read back as they were. Why: a tab or a quote
    /// inside a cell would shift the row and values would fall into wrong columns. How: cells with
    /// quotes, tabs and nothing are written and read, and a quote that never closes is tried.
    #[test]
    fn quoted_cells_are_read_back() {
        let cells = ["çay", "\"ince\" belli", "iki\tsütun", ""];
        let text = cells.map(quote).join("\t") + "\r\nson";
        let rows = clip(&text);
        assert_eq!(rows[0], ["çay", "\"ince\" belli", "iki sütun", ""]);
        assert_eq!(rows[1], ["son"]);
        assert_eq!(clip("\"açık\ta"), [["\"açık", "a"]]);
    }
}
