use crate::_stubs::TermChunks;

/// A match located within the flattened plaintext of the scrollback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    /// Index into the flattened plaintext lines.
    pub line: usize,
    /// Byte offset within that line.
    pub col: usize,
    /// Length of the match in bytes.
    pub len: usize,
}

/// Search index over the rendered plaintext of a chunk stream.
#[derive(Debug, Clone, Default)]
pub struct SearchIndex {
    /// Plaintext lines with ANSI escapes stripped.
    pub lines: Vec<String>,
}

impl SearchIndex {
    pub fn build(chunks: &TermChunks) -> Self {
        let mut lines: Vec<String> = Vec::new();
        let mut current = String::new();
        for chunk in chunks {
            for ch in strip_ansi(&chunk.text).chars() {
                if ch == '\n' {
                    lines.push(std::mem::take(&mut current));
                } else {
                    current.push(ch);
                }
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        SearchIndex { lines }
    }

    pub fn search(&self, needle: &str) -> Vec<Match> {
        let mut out = Vec::new();
        if needle.is_empty() {
            return out;
        }
        for (i, line) in self.lines.iter().enumerate() {
            let mut start = 0;
            while let Some(pos) = line[start..].find(needle) {
                let col = start + pos;
                out.push(Match {
                    line: i,
                    col,
                    len: needle.len(),
                });
                start = col + needle.len().max(1);
                if start >= line.len() {
                    break;
                }
            }
        }
        out
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }
}

/// Strip ANSI CSI / OSC escape sequences. Kept public so the pager widget can
/// reuse it for visible-width calculations.
pub fn strip_ansi(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut plain_text = String::with_capacity(bytes.len());
    let mut offset = 0;

    while offset < bytes.len() {
        if bytes[offset] == 0x1B && offset + 1 < bytes.len() {
            let next = bytes[offset + 1];
            if next == b'[' {
                offset += 2;
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    offset += 1;
                    if (0x40..=0x7E).contains(&byte) {
                        break;
                    }
                }
                continue;
            } else if next == b']' {
                offset += 2;
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if byte == 0x07 {
                        offset += 1;
                        break;
                    }
                    if byte == 0x1B && offset + 1 < bytes.len() && bytes[offset + 1] == b'\\' {
                        offset += 2;
                        break;
                    }
                    offset += 1;
                }
                continue;
            } else {
                offset += 2;
                continue;
            }
        }

        let ch_len = utf8_char_len(bytes[offset]);
        let end = (offset + ch_len).min(bytes.len());
        plain_text.push_str(std::str::from_utf8(&bytes[offset..end]).unwrap_or(""));
        offset = end;
    }

    plain_text
}

fn utf8_char_len(b: u8) -> usize {
    if b < 0xC0 {
        1
    } else if b < 0xE0 {
        2
    } else if b < 0xF0 {
        3
    } else {
        4
    }
}
