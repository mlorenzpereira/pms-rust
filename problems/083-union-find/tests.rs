    #[test]
    fn new_structure_has_singleton_sets() {
        let uf = UnionFind::new(5);
        assert_eq!(uf.count(), 5);
    }

    #[test]
    fn union_reports_whether_it_merged() {
        let mut uf = UnionFind::new(3);
        assert!(uf.union(0, 1));
        assert!(!uf.union(1, 0));
        assert!(!uf.union(2, 2));
        assert_eq!(uf.count(), 2);
    }

    #[test]
    fn connectivity_is_transitive() {
        let mut uf = UnionFind::new(4);
        uf.union(0, 1);
        uf.union(1, 2);
        assert!(uf.connected(0, 2));
        assert!(!uf.connected(0, 3));
    }

    #[test]
    fn count_components_examples() {
        assert_eq!(count_components(6, &[(0, 1), (1, 2), (3, 4)]), 3);
        assert_eq!(count_components(0, &[]), 0);
        assert_eq!(count_components(4, &[]), 4);
    }

    #[test]
    fn long_chain_collapses_to_one_set() {
        let mut uf = UnionFind::new(1000);
        for i in 0..999 {
            uf.union(i, i + 1);
        }
        assert!(uf.connected(0, 999));
        assert_eq!(uf.count(), 1);
    }
