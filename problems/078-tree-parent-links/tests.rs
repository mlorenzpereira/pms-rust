    #[test]
    fn new_node_is_a_root_with_depth_zero() {
        let n = new_node("solo");
        assert!(parent_of(&n).is_none());
        assert_eq!(depth(&n), 0);
        assert_eq!(path_to_root(&n), vec!["solo".to_string()]);
    }

    #[test]
    fn depth_and_path_follow_parents() {
        let root = new_node("root");
        let mid = new_node("mid");
        let leaf = new_node("leaf");
        add_child(&root, &mid);
        add_child(&mid, &leaf);
        assert_eq!(depth(&leaf), 2);
        assert_eq!(depth(&root), 0);
        assert_eq!(path_to_root(&leaf), vec!["leaf", "mid", "root"]);
    }

    #[test]
    fn parent_is_reachable_and_children_are_recorded() {
        let root = new_node("root");
        let a = new_node("a");
        let b = new_node("b");
        add_child(&root, &a);
        add_child(&root, &b);
        assert_eq!(root.borrow().children.len(), 2);
        let p = parent_of(&b).expect("b should have a parent");
        assert!(Rc::ptr_eq(&p, &root));
    }

    #[test]
    fn weak_parent_link_does_not_keep_parent_alive() {
        let child = new_node("c");
        {
            let root = new_node("r");
            add_child(&root, &child);
            assert!(parent_of(&child).is_some());
        }
        assert!(parent_of(&child).is_none());
        assert_eq!(depth(&child), 0);
    }
