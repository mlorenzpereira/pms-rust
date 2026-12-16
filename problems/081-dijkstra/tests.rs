    #[test]
    fn classic_example() {
        let g = vec![
            vec![(1, 4), (2, 1)],
            vec![(3, 1)],
            vec![(1, 2), (3, 5)],
            vec![],
            vec![],
        ];
        assert_eq!(
            dijkstra(&g, 0),
            vec![Some(0), Some(3), Some(1), Some(4), None]
        );
    }

    #[test]
    fn prefers_cheaper_longer_path() {
        let g = vec![vec![(1, 10), (2, 1)], vec![], vec![(1, 1)]];
        assert_eq!(dijkstra(&g, 0)[1], Some(2));
    }

    #[test]
    fn edges_are_directed() {
        let g = vec![vec![(1, 7)], vec![]];
        assert_eq!(dijkstra(&g, 1), vec![None, Some(0)]);
    }

    #[test]
    fn out_of_range_start_and_empty_graph() {
        let g = vec![vec![(1, 1)], vec![]];
        assert_eq!(dijkstra(&g, 9), vec![None, None]);
        assert_eq!(dijkstra(&[], 0), Vec::<Option<u32>>::new());
    }
