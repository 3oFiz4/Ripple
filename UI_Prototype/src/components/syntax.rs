use crate::code_themes::CodeTheme;
use crate::theme::Fonts;
use eframe::egui::{text::LayoutJob, Color32, FontId, TextFormat};

const KEYWORDS: &[&str] = &[
    "let", "const", "var", "function", "local", "return", "if", "then", "else", "elseif", "end",
    "for", "while", "do", "in", "break", "continue", "and", "or", "not", "true", "false", "nil",
    "null",
];

/// Zero-dependency syntax highlighter driven by the active `CodeTheme`.
pub fn highlight_code(
    text: &str,
    theme: CodeTheme,
    font_size: f32,
    line_height: f32,
    wrap_width: f32,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;

    let fmt = |font_id: FontId, color: Color32| TextFormat {
        font_id,
        color,
        line_height: Some(line_height),
        ..Default::default()
    };

    let kw_fmt = fmt(Fonts::bold(font_size), theme.keyword);
    let ident_fmt = fmt(Fonts::regular(font_size), theme.ident);
    let fn_fmt = fmt(Fonts::bold_italic(font_size), theme.function);
    let str_fmt = fmt(Fonts::italic(font_size), theme.string);
    let num_fmt = fmt(Fonts::regular(font_size), theme.number);
    let op_fmt = fmt(Fonts::regular(font_size), theme.operator);
    let brk_fmt = fmt(Fonts::regular(font_size), theme.bracket);
    let cmt_fmt = fmt(Fonts::italic(font_size), theme.comment);

    let bytes = text.as_bytes();
    let len = text.len();
    let mut i = 0;
    let mut after_function_kw = false;

    while i < len {
        let rest = &text[i..];

        // Line comments: `--` (Lua) or `//` (JS)
        if rest.starts_with("--") || rest.starts_with("//") {
            let end = rest.find('\n').map(|n| i + n).unwrap_or(len);
            job.append(&text[i..end], 0.0, cmt_fmt.clone());
            i = end;
            after_function_kw = false;
            continue;
        }

        let ch = rest.chars().next().unwrap();
        let ch_len = ch.len_utf8();

        // Strings: standard `"..."`, `'...'`, or typographic smart quotes `“...”`
        if ch == '"' || ch == '\'' || ch == '\u{201C}' {
            let close_ch = if ch == '\u{201C}' { '\u{201D}' } else { ch };
            let start = i;
            i += ch_len;
            while i < len {
                let c = text[i..].chars().next().unwrap();
                let cl = c.len_utf8();
                i += cl;
                if c == '\\' && i < len {
                    let esc = text[i..].chars().next().unwrap();
                    i += esc.len_utf8();
                } else if c == close_ch || c == '\n' {
                    break;
                }
            }
            job.append(&text[start..i], 0.0, str_fmt.clone());
            after_function_kw = false;
            continue;
        }

        // Identifiers & Keywords
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            i += ch_len;
            while i < len {
                let b = bytes[i];
                if b.is_ascii_alphanumeric() || b == b'_' {
                    i += 1;
                } else {
                    break;
                }
            }
            let word = &text[start..i];

            // Look ahead past optional spaces for `(` to detect function calls
            let mut look = i;
            while look < len && (bytes[look] == b' ' || bytes[look] == b'\t') {
                look += 1;
            }
            let followed_by_paren = look < len && bytes[look] == b'(';

            if KEYWORDS.contains(&word) {
                job.append(word, 0.0, kw_fmt.clone());
                after_function_kw = word == "function";
            } else if after_function_kw || followed_by_paren {
                job.append(word, 0.0, fn_fmt.clone());
                after_function_kw = false;
            } else {
                job.append(word, 0.0, ident_fmt.clone());
                after_function_kw = false;
            }
            continue;
        }

        // Numbers
        if ch.is_ascii_digit() {
            let start = i;
            i += ch_len;
            while i < len {
                let b = bytes[i];
                if b.is_ascii_digit() || b == b'.' || b == b'_' {
                    i += 1;
                } else {
                    break;
                }
            }
            job.append(&text[start..i], 0.0, num_fmt.clone());
            after_function_kw = false;
            continue;
        }

        // Whitespace
        if ch.is_whitespace() {
            let start = i;
            i += ch_len;
            while i < len {
                let c = text[i..].chars().next().unwrap();
                if c.is_whitespace() {
                    i += c.len_utf8();
                } else {
                    break;
                }
            }
            if text[start..i].contains('\n') {
                after_function_kw = false;
            }
            job.append(&text[start..i], 0.0, ident_fmt.clone());
            continue;
        }

        // Brackets vs operators/punctuation
        let token_fmt = match ch {
            '(' | ')' | '{' | '}' | '[' | ']' => brk_fmt.clone(),
            _ => op_fmt.clone(),
        };
        job.append(&text[i..i + ch_len], 0.0, token_fmt);
        i += ch_len;
        after_function_kw = false;
    }

    if job.is_empty() {
        job.append("", 0.0, ident_fmt);
    }

    job
}
