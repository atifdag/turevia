use accesskit::{Node, NodeId, Role, TextPosition, TextSelection};
use iced::advanced::text::editor::{Cursor, Position};

/// Bir parçadaki en çok karakter; kelimelerin yeri bir baytla tutulur.\
/// The most characters in one run; the place of a word is kept in one byte.
const RUN: usize = 255;

/// Kutudaki yazıyı ve imleci ekran okuyucunun harf harf gezebileceği parçalara çevirir. Parçalar
/// kutunun içine konur; kimliklerini `id` verir. İmleç karakter sayısıyla verilir: seçimin başı ve
/// imlecin yeri.\
/// Turns the text in the box and the caret into runs the screen reader can walk letter by letter.
/// The runs are put inside the box, and `id` gives their identities. The caret is given in
/// characters: the start of the selection and the place of the caret.
pub(crate) fn runs(
    field: &mut Node,
    text: &str,
    caret: Option<[usize; 2]>,
    mut id: impl FnMut(usize) -> NodeId,
) -> Vec<(NodeId, Node)> {
    let mut parts = vec![Vec::new()];
    for letter in text.chars() {
        let last = parts.last_mut().expect("en az bir parça vardır");
        last.push(letter);
        if letter == '\n' || last.len() == RUN {
            parts.push(Vec::new());
        }
    }
    let ids = (0..parts.len()).map(&mut id).collect::<Vec<_>>();
    if let Some(caret) = caret {
        let [anchor, focus] = caret.map(|at| place(&parts, &ids, at));
        field.set_text_selection(TextSelection { anchor, focus });
    }
    field.set_children(ids.clone());
    let mut nodes = Vec::new();
    let mut joined = false;
    let mut before = ' ';
    for (at, part) in parts.iter().enumerate() {
        let mut node = Node::new(Role::TextRun);
        node.set_value(part.iter().collect::<String>());
        let lengths = part.iter().map(|letter| letter.len_utf8() as u8);
        node.set_character_lengths(lengths.collect::<Vec<_>>());
        let mut words = Vec::new();
        for (index, &letter) in (0..=u8::MAX).zip(part) {
            if before.is_whitespace() && !letter.is_whitespace() {
                words.push(index);
            }
            before = letter;
        }
        node.set_word_starts(words);
        if joined {
            node.set_previous_on_line(ids[at - 1]);
        }
        joined = at + 1 < ids.len() && part.last() != Some(&'\n');
        if joined {
            node.set_next_on_line(ids[at + 1]);
        }
        nodes.push((ids[at], node));
    }
    nodes
}

fn place(parts: &[Vec<char>], ids: &[NodeId], mut at: usize) -> TextPosition {
    for (part, &node) in parts.iter().zip(ids) {
        if at < part.len() {
            return TextPosition {
                node,
                character_index: at,
            };
        }
        at -= part.len();
    }
    TextPosition {
        node: ids[ids.len() - 1],
        character_index: parts[parts.len() - 1].len(),
    }
}

/// Çok satırlı kutunun imleci, yazının başından karakter sayısıyla. Iced satırın içindeki yeri
/// bayt sayısıyla verir.\
/// The caret of a box with many lines, in characters from the start of the text. Iced gives the
/// place within the line in bytes.
pub(crate) fn caret(text: &str, cursor: Cursor) -> [usize; 2] {
    let count = |at: Position| {
        let mut lines = text.split('\n');
        let above: usize = lines
            .by_ref()
            .take(at.line)
            .map(|line| line.chars().count() + 1)
            .sum();
        let line = lines.next().unwrap_or_default();
        let inside = line
            .char_indices()
            .take_while(|(byte, _)| *byte < at.column);
        above + inside.count()
    };
    let now = count(cursor.position);
    [cursor.selection.map_or(now, count), now]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: kutudaki yazının ve imlecin parçalara çevrilmesi. Niçin: Linux'ta Orca yazıyı yalnız
    /// parçalardan okur; parça yanlışsa kutuda ne yazdığı duyulmaz veya imleç başka harftedir.
    /// Nasıl: iki satırlı yazı ile uzun bir satır çevrilir; imlecin satırı ve harfi ölçülür.
    /// What: the text in a box and the caret turned into runs. Why: on Linux Orca reads the text
    /// only from the runs; if a run is wrong, what the box says is not heard or the caret is on
    /// another letter. How: a text of two lines and a long line are turned; the line and the letter
    /// of the caret are measured.
    #[test]
    fn typed_text_is_turned_into_runs() {
        let id = |at: usize| NodeId(at as u64 + 10);
        let text = "Çay, şeker\nsüt";
        let cursor = Cursor {
            position: Position { line: 1, column: 3 },
            selection: None,
        };
        assert_eq!(caret(text, cursor), [13, 13]);
        let mut field = Node::new(Role::MultilineTextInput);
        let nodes = runs(&mut field, text, Some([0, 13]), id);
        let run = &nodes[0].1;
        assert_eq!(run.value(), Some("Çay, şeker\n"));
        assert_eq!(run.character_lengths()[0], 2);
        assert_eq!(run.word_starts(), [0, 5]);
        let selection = field.text_selection().expect("seçim");
        assert_eq!(selection.focus.node, id(1));
        assert_eq!(selection.focus.character_index, 2);
        assert_eq!(selection.anchor.node, id(0));

        let nodes = runs(&mut field, &"a".repeat(300), Some([300, 300]), id);
        assert_eq!(nodes[0].1.next_on_line(), Some(id(1)));
        assert_eq!(nodes[1].1.word_starts(), [0u8; 0]);
        let selection = field.text_selection().expect("seçim");
        assert_eq!(selection.focus.character_index, 45);

        assert_eq!(runs(&mut field, "", Some([0, 0]), id).len(), 1);
    }
}
