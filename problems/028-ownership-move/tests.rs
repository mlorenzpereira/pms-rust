    #[test]
    fn shout_takes_ownership_and_uppercases() {
        assert_eq!(shout(String::from("hi")), "HI!");
    }

    #[test]
    fn shout_ref_borrows() {
        let s = String::from("hey");
        let r = shout_ref(&s);
        assert_eq!(r, "HEY!");
        assert_eq!(s, "hey");
    }

    #[test]
    fn shout_handles_empty_string() {
        assert_eq!(shout(String::new()), "!");
    }

    #[test]
    fn shout_ref_can_be_called_repeatedly() {
        let s = String::from("a");
        assert_eq!(shout_ref(&s), shout_ref(&s));
    }
