// normaliza texto antes de indexar/buscar

const STOP_WORDS: &[&str] = &[
    "a", "o", "e", "de", "da", "do", "em", "para", "com", "um", "uma", "os", "as", "no", "na",
];

pub fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'õ' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other if other.is_alphanumeric() || other == ' ' => other,
            _ => ' ',
        })
        .collect()
}

pub fn tokenize(text: &str) -> Vec<String> {
    normalize(text)
        .split_whitespace()
        .filter(|t| t.len() > 1)
        .filter(|t| !STOP_WORDS.contains(t))
        .map(|t| t.to_string())
        .collect()
}

pub fn tokens_to_key(tokens: &[String]) -> String {
    let mut sorted = tokens.to_vec();
    sorted.sort();
    sorted.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_tira_acento() {
        assert_eq!(normalize("Café"), "cafe");
    }

    #[test]
    fn tokenize_remove_stop_word() {
        let tokens = tokenize("mouse de gamer");
        assert!(tokens.contains(&"mouse".to_string()));
        assert!(tokens.contains(&"gamer".to_string()));
        assert!(!tokens.contains(&"de".to_string()));
    }

    #[test]
    fn tokens_to_key_ordenado() {
        let tokens = vec!["b".into(), "a".into()];
        assert_eq!(tokens_to_key(&tokens), "a b");
    }
}
