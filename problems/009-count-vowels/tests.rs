    #[test]
    fn lowercase_word() {
        assert_eq!(count_vowels("hello"), 2);
    }

    #[test]
    fn uppercase_and_mixed_case() {
        assert_eq!(count_vowels("AEIOU"), 5);
        assert_eq!(count_vowels("Rust Lang"), 2);
    }

    #[test]
    fn no_vowels_and_empty() {
        assert_eq!(count_vowels("rhythm"), 0);
        assert_eq!(count_vowels(""), 0);
    }

    #[test]
    fn counts_vowels_in_sentence() {
        assert_eq!(count_vowels("Programming in Rust"), 5);
    }
