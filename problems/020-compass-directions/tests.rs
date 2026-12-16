    #[test]
    fn turn_left_is_counter_clockwise() {
        assert_eq!(Direction::North.turn_left(), Direction::West);
        assert_eq!(Direction::West.turn_left(), Direction::South);
    }

    #[test]
    fn turn_right_is_clockwise() {
        assert_eq!(Direction::North.turn_right(), Direction::East);
        assert_eq!(Direction::East.turn_right(), Direction::South);
    }

    #[test]
    fn four_left_turns_return_to_start() {
        let mut d = Direction::South;
        for _ in 0..4 {
            d = d.turn_left();
        }
        assert_eq!(d, Direction::South);
    }

    #[test]
    fn opposite_pairs() {
        assert_eq!(Direction::East.opposite(), Direction::West);
        assert_eq!(Direction::North.opposite(), Direction::South);
        assert_eq!(Direction::South.opposite().opposite(), Direction::South);
    }
