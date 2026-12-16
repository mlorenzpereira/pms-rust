    fn item_ids(v: &serde_json::Value) -> Vec<u64> {
        v["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_u64().unwrap())
            .collect()
    }

    #[tokio::test]
    async fn default_page_has_first_five_by_id() {
        let res = app().oneshot(get("/products")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        assert_eq!(v["page"], 1);
        assert_eq!(v["per_page"], 5);
        assert_eq!(v["total"], 8);
        assert_eq!(item_ids(&v), vec![1, 2, 3, 4, 5]);
    }

    #[tokio::test]
    async fn second_page_holds_remainder() {
        let res = app().oneshot(get("/products?page=2")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(v["page"], 2);
        assert_eq!(v["total"], 8);
        assert_eq!(item_ids(&v), vec![6, 7, 8]);
    }

    #[tokio::test]
    async fn category_filter_is_exact() {
        let res = app().oneshot(get("/products?category=office")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(v["total"], 3);
        assert_eq!(item_ids(&v), vec![4, 5, 8]);
    }

    #[tokio::test]
    async fn search_is_case_insensitive_substring() {
        let res = app().oneshot(get("/products?q=LAMP")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(v["total"], 1);
        assert_eq!(item_ids(&v), vec![3]);
    }

    #[tokio::test]
    async fn sort_by_price_descending() {
        let res = app().oneshot(get("/products?sort=-price&per_page=3")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(item_ids(&v), vec![7, 6, 1]);
        assert_eq!(v["total"], 8);
    }

    #[tokio::test]
    async fn filter_sort_and_paging_combine() {
        let res = app()
            .oneshot(get("/products?category=electronics&sort=name&per_page=2"))
            .await
            .unwrap();
        let v = body_json(res).await;
        assert_eq!(v["total"], 3);
        assert_eq!(item_ids(&v), vec![1, 7]);
    }

    #[tokio::test]
    async fn per_page_is_capped_at_twenty() {
        let res = app().oneshot(get("/products?per_page=100")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(v["per_page"], 20);
        assert_eq!(item_ids(&v).len(), 8);
    }

    #[tokio::test]
    async fn bad_sort_or_zero_page_is_400() {
        let res = app().oneshot(get("/products?sort=color")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        let res = app().oneshot(get("/products?page=0")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }
