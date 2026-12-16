    #[test]
    fn reverses_ascii() {
        assert_eq!(reverse("hello"), "olleh");
        assert_eq!(reverse("abc"), "cba");
    }

    #[test]
    fn empty_string() {
        assert_eq!(reverse(""), "");
    }

    #[test]
    fn keeps_multibyte_characters_intact() {
        assert_eq!(reverse("héllo"), "olléh");
        assert_eq!(reverse("日本"), "本日");
    }

    #[test]
    fn reverse_twice_is_identity() {
        assert_eq!(reverse(&reverse("rustacean")), "rustacean");
    }
