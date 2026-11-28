//! An outline as a Markdown bullet list, for a text editor: one bullet an
//! item, indented two spaces a level, its text exactly as it is. A text of
//! more than one line, or one that starts with a fence, is fenced under
//! its bullet, so no line of it reads as a bullet.
//!
//! Reading is the inverse of writing: read(write(x)) is x for any items
//! whose depths step down by one at most. It also reads what people type:
//! `*` or `+` for `-`, tabs, a line an editor wrapped (joined to its item
//! with a space), and a line with no bullet, which is an item of its own.

/// An item as a line of the list: its depth under the first, its text,
/// and the lines of the file it was read from (first, last), counted from 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bullet {
    pub depth: usize,
    pub text: String,
    pub lines: (usize, usize),
}

/// The items, each by its depth and text, as a bullet list.
pub fn write(items: &[(usize, &str)]) -> String {
    let mut out = String::new();
    for (depth, text) in items {
        let indent = "  ".repeat(*depth);
        if needs_fence(text) {
            let fence = fence_for(text);
            out.push_str(&format!("{indent}- {fence}\n"));
            for line in text.split('\n') {
                out.push_str(&format!("{indent}  {line}\n"));
            }
            out.push_str(&format!("{indent}  {fence}\n"));
        } else {
            out.push_str(&format!("{indent}- {text}\n"));
        }
    }
    out
}

/// Whether a text is fenced: it has a line break, or starts as a fence does.
fn needs_fence(text: &str) -> bool {
    text.contains('\n') || text.starts_with("```")
}

/// A fence longer than any run of backticks that starts a line of the text.
fn fence_for(text: &str) -> String {
    let run = |line: &str| line.trim_start().chars().take_while(|c| *c == '`').count();
    let longest = text.split('\n').map(run).max().unwrap_or(0);
    "`".repeat(longest.max(2) + 1)
}

/// The items of a bullet list, in order.
pub fn read(file: &str) -> Vec<Bullet> {
    // str::lines ends a line at "\n" or "\r\n".
    let lines: Vec<&str> = file.lines().collect();
    let mut reader = Reader::default();
    let mut at = 0;
    while at < lines.len() {
        at = reader.line(&lines, at);
    }
    reader.items
}

/// A list being read: the items so far, the indents of the open items
/// with their depths, and whether the last line was part of an item, so a
/// wrapped line joins it.
#[derive(Default)]
struct Reader {
    items: Vec<Bullet>,
    open: Vec<(usize, usize)>,
    joinable: bool,
}

impl Reader {
    /// Read the line at `at`, and any it opens; the line after them.
    fn line(&mut self, lines: &[&str], at: usize) -> usize {
        let (indent, rest) = indented(lines[at]);
        if rest.is_empty() {
            self.joinable = false;
            return at + 1;
        }
        if let Some(text) = bullet(rest) {
            return self.item(lines, at, indent, text);
        }
        if self.joinable && indent > self.open.last().map_or(0, |o| o.0) {
            let last = self.items.last_mut().expect("joinable after an item");
            last.text = format!("{} {rest}", last.text);
            last.lines.1 = at;
            return at + 1;
        }
        self.item(lines, at, indent, rest)
    }

    /// An item at an indent, from the line at `at`: fenced, its text runs
    /// to the fence that closes it. The line after it.
    fn item(&mut self, lines: &[&str], at: usize, indent: usize, first: &str) -> usize {
        let depth = self.depth_at(indent);
        let (text, last) = match fence_of(first) {
            Some(fence) => fenced(lines, at, indent + 2, fence),
            None => (first.to_string(), at),
        };
        self.items.push(Bullet {
            depth,
            text,
            lines: (at, last),
        });
        self.joinable = last == at;
        last + 1
    }

    /// The depth of an item at an indent: under the nearest open item
    /// indented less, beside one indented as much.
    fn depth_at(&mut self, indent: usize) -> usize {
        while self.open.last().is_some_and(|o| o.0 > indent) {
            self.open.pop();
        }
        let depth = match self.open.last() {
            Some(&(i, d)) if i == indent => {
                self.open.pop();
                d
            }
            Some(&(_, d)) => d + 1,
            None => 0,
        };
        self.open.push((indent, depth));
        depth
    }
}

/// A line's indent, in columns (a tab to the next multiple of 4), and the
/// rest of it.
fn indented(line: &str) -> (usize, &str) {
    let mut columns = 0;
    for (i, c) in line.char_indices() {
        match c {
            ' ' => columns += 1,
            '\t' => columns += 4 - columns % 4,
            _ => return (columns, &line[i..]),
        }
    }
    (columns, "")
}

/// The text after a bullet's mark, if the line starts with one.
fn bullet(rest: &str) -> Option<&str> {
    let after = rest.strip_prefix(['-', '*', '+'])?;
    match after.strip_prefix(' ') {
        Some(text) => Some(text),
        None => after.is_empty().then_some(""),
    }
}

/// The fence an item's first line opens, if it opens one.
fn fence_of(first: &str) -> Option<&str> {
    let run = first.chars().take_while(|c| *c == '`').count();
    (run >= 3 && first.len() == run).then(|| &first[..run])
}

/// A fenced text: the lines after the opening one, each without the text's
/// column of indent, up to the line that is the fence alone. Its text, and
/// the line of the closing fence (or the last line, if none closes it).
fn fenced(lines: &[&str], open: usize, column: usize, fence: &str) -> (String, usize) {
    let mut text = vec![];
    for (i, line) in lines.iter().enumerate().skip(open + 1) {
        let inner = without_indent(line, column);
        if inner == fence {
            return (text.join("\n"), i);
        }
        text.push(inner);
    }
    (text.join("\n"), lines.len() - 1)
}

/// A line without up to this many columns of leading spaces.
fn without_indent(line: &str, column: usize) -> &str {
    let spaces = line.bytes().take(column).take_while(|b| *b == b' ').count();
    &line[spaces..]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(of: &[Bullet]) -> Vec<(usize, String)> {
        of.iter().map(|b| (b.depth, b.text.clone())).collect()
    }

    fn round_trip(given: &[(usize, &str)]) {
        let written = write(given);
        let back = items(&read(&written));
        let want: Vec<(usize, String)> = given.iter().map(|(d, t)| (*d, t.to_string())).collect();
        assert_eq!(back, want, "written:\n{written}");
    }

    #[test]
    fn texts_markdown_would_change_come_back_as_they_were() {
        // Catches a text read as Markdown: each of these changed, or was
        // lost, through Pandoc (measured 28 November 2026).
        round_trip(&[
            (0, "*emphasis* and _under_ and **strong**"),
            (0, "Trailing space "),
            (0, "Back\\slash"),
            (0, "See [[Buran]] and [[Energia|the rocket]]."),
            (0, "Price $5 and $10, A < B & C."),
            (0, "1988. The flight"),
            (0, "# not a heading"),
            (0, "- not a bullet"),
            (0, "  two spaces first"),
            (0, ""),
            (0, "```rust"),
        ]);
    }

    #[test]
    fn depth_comes_back_however_the_outline_nests() {
        // Catches nesting lost: a leaf after a deeper branch is its
        // parent's child, not the branch's, as headings cannot say.
        round_trip(&[
            (0, "Alpha"),
            (1, "Beta"),
            (2, "Gamma"),
            (1, "Delta"),
            (0, "Epsilon"),
        ]);
    }

    #[test]
    fn a_text_of_many_lines_is_fenced_and_comes_back_whole() {
        // Catches a line of a code block read as an item, or a blank line
        // in it ending it.
        let code = "fn main() {\n\n    - not a bullet\n``` not a fence\n}";
        round_trip(&[(0, "Code:"), (1, code), (1, "after")]);
        round_trip(&[(0, "```\ninner fence\n```")]);
    }

    #[test]
    fn random_outlines_come_back_as_they_were() {
        // Catches any text or nesting the reader does not return, over
        // texts made of the characters that mark Markdown.
        let mut seed: u64 = 0x2026_1128;
        let mut next = move |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let alphabet: Vec<char> = "ab -*+#`>|\\\n\t.1 [](){}_$<&".chars().collect();
        for _ in 0..500 {
            let mut given: Vec<(usize, String)> = vec![];
            for _ in 0..next(8) {
                let most = given.last().map_or(0, |(d, _)| d + 1);
                let depth = next(most as u64 + 1) as usize;
                let len = next(12) as usize;
                let text: String = (0..len)
                    .map(|_| alphabet[next(alphabet.len() as u64) as usize])
                    .collect();
                given.push((depth, text));
            }
            let borrowed: Vec<(usize, &str)> =
                given.iter().map(|(d, t)| (*d, t.as_str())).collect();
            round_trip(&borrowed);
        }
    }

    #[test]
    fn what_people_type_reads_as_items() {
        // Catches a common way of writing a list taken for something else.
        let typed =
            "* one\r\n\t+ two, wrapped\n\t  by the editor\n\nthree, no bullet\n-\n    - deeper";
        let want = vec![
            (0, "one".to_string()),
            (1, "two, wrapped by the editor".to_string()),
            (0, "three, no bullet".to_string()),
            (0, String::new()),
            (1, "deeper".to_string()),
        ];
        assert_eq!(items(&read(typed)), want);
    }

    #[test]
    fn each_item_knows_its_lines() {
        // Catches lines counted wrong, which would put a language server's
        // warning on the wrong item.
        let file = write(&[(0, "a"), (1, "b\nc"), (0, "d")]);
        let lines: Vec<(usize, usize)> = read(&file).iter().map(|b| b.lines).collect();
        assert_eq!(lines, [(0, 0), (1, 4), (5, 5)]);
    }

    #[test]
    fn nothing_reads_as_no_items() {
        assert!(read("").is_empty());
        assert!(read("\n\n  \n").is_empty());
    }
}
