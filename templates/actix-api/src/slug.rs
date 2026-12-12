pub fn from_title(title: &str) -> Option<String> {
    let words: Vec<_> = title
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    if words.is_empty() {
        return None;
    }
    Some(words.join("-").to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::from_title;

    #[test]
    fn joins_words_and_rejects_empty_titles() {
        assert_eq!(
            from_title("First Project!").as_deref(),
            Some("first-project")
        );
        assert_eq!(from_title("  !  "), None);
    }
}
