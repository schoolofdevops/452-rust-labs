/// Split text into lower-cased tokens. Punctuation stays.
pub fn tokens(text: &str) -> Vec<String> {
    text.split_whitespace().map(|t| t.to_lowercase()).collect()
}
