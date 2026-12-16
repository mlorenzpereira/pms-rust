    #[test]
    fn classic_phrase() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
    }

    #[test]
    fn ignores_punctuation_and_case() {
        assert!(is_palindrome("No 'x' in Nixon"));
        assert!(is_palindrome("Racecar"));
    }

    #[test]
    fn non_palindromes() {
        assert!(!is_palindrome("race a car"));
        assert!(!is_palindrome("ab"));
    }

    #[test]
    fn empty_is_palindrome() {
        assert!(is_palindrome(""));
        assert!(is_palindrome("   ...   "));
    }
