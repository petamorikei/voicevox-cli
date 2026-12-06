const SENTENCE_ENDINGS: [char; 7] = ['。', '！', '？', '.', '!', '?', '\n'];
const CLOSING_CHARS: [char; 8] = ['」', '』', '）', ')', '】', '"', '\'', '”'];
/// Endings that end a sentence wherever they appear.
const FULL_WIDTH_ENDINGS: [char; 3] = ['。', '！', '？'];

/// Splits text into sentences so that each one can be synthesized and played independently.
/// Sentences are never split in the middle, so that intonation is predicted from the whole
/// sentence (long sentences are segmented by `Engine::synthesize` after analysis instead).
/// Chunks without any pronounceable characters (e.g. a lone "」") are dropped.
pub fn split_text(text: &str) -> Vec<String> {
    split_into_sentences(text)
        .into_iter()
        .map(|chunk| chunk.trim().to_string())
        .filter(|chunk| chunk.chars().any(char::is_alphanumeric))
        .collect()
}

fn split_into_sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut sentences = Vec::new();
    let mut current_sentence = String::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        current_sentence.push(ch);
        i += 1;

        if SENTENCE_ENDINGS.contains(&ch) {
            // Keep closing brackets/quotes with the sentence they close.
            let start = i - 1;
            while i < chars.len()
                && (CLOSING_CHARS.contains(&chars[i]) || SENTENCE_ENDINGS.contains(&chars[i]))
            {
                current_sentence.push(chars[i]);
                i += 1;
            }
            if ends_sentence(&chars[start..i], chars.get(i)) {
                sentences.push(std::mem::take(&mut current_sentence));
            }
        }
    }

    if !current_sentence.trim().is_empty() {
        sentences.push(current_sentence);
    }

    sentences
}

/// Whether a run of sentence endings and closing brackets ends the sentence. Full-width endings
/// and line breaks always do; half-width ones only before whitespace or the end of the text, so
/// that "0.5" or "v0.9.0" is not split.
fn ends_sentence(run: &[char], next: Option<&char>) -> bool {
    run.iter()
        .any(|c| FULL_WIDTH_ENDINGS.contains(c) || *c == '\n')
        || next.is_none_or(|c| c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_by_sentence() {
        assert_eq!(
            split_text("こんにちは。元気ですか？はい！"),
            ["こんにちは。", "元気ですか？", "はい！"]
        );
    }

    #[test]
    fn keeps_closing_brackets_with_sentence() {
        assert_eq!(
            split_text("彼は「行くよ。」と言った。"),
            ["彼は「行くよ。」", "と言った。"]
        );
    }

    #[test]
    fn splits_on_newlines_and_drops_empty_chunks() {
        assert_eq!(split_text("一行目\n\n二行目\n"), ["一行目", "二行目"]);
        assert!(split_text("。。」\n").is_empty());
    }

    #[test]
    fn text_without_sentence_ending_is_one_chunk() {
        assert_eq!(split_text("こんにちは"), ["こんにちは"]);
    }

    #[test]
    fn long_sentence_is_not_split() {
        let part = "あ".repeat(60);
        let text = format!("{part}、{part}、{part}。");
        assert_eq!(split_text(&text), [text]);
    }

    #[test]
    fn half_width_endings_end_sentences_only_before_whitespace() {
        assert_eq!(split_text("0.5秒待つ"), ["0.5秒待つ"]);
        assert_eq!(split_text("v0.9.0です"), ["v0.9.0です"]);
        assert_eq!(split_text("e.g. これ"), ["e.g.", "これ"]);
        assert_eq!(split_text("Hello. World!"), ["Hello.", "World!"]);
        assert_eq!(split_text("Hello.\nWorld"), ["Hello.", "World"]);
        assert_eq!(
            split_text("「Yes.」と言った。次"),
            ["「Yes.」と言った。", "次"]
        );
    }
}
