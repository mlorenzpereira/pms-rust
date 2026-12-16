    fn delete_req(uri: &str) -> Request<Body> {
        Request::builder()
            .method(Method::DELETE)
            .uri(uri)
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn create_returns_201_with_id() {
        let res = app()
            .oneshot(json_request("POST", "/todos", serde_json::json!({"title": "buy milk"})))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let v = body_json(res).await;
        assert_eq!(v["id"], 1);
        assert_eq!(v["title"], "buy milk");
        assert_eq!(v["done"], false);
    }

    #[tokio::test]
    async fn list_is_sorted_by_id() {
        let router = app();
        for title in ["first", "second"] {
            router
                .clone()
                .oneshot(json_request("POST", "/todos", serde_json::json!({"title": title})))
                .await
                .unwrap();
        }
        let res = router.clone().oneshot(get("/todos")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        let titles: Vec<&str> = v
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, vec!["first", "second"]);
    }

    #[tokio::test]
    async fn missing_todo_is_404() {
        let res = app().oneshot(get("/todos/42")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn update_replaces_title_and_done() {
        let router = app();
        router
            .clone()
            .oneshot(json_request("POST", "/todos", serde_json::json!({"title": "draft"})))
            .await
            .unwrap();
        let res = router
            .clone()
            .oneshot(json_request(
                "PUT",
                "/todos/1",
                serde_json::json!({"title": "final", "done": true}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        assert_eq!(v["title"], "final");
        assert_eq!(v["done"], true);
        let res = router.clone().oneshot(get("/todos/1")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(v["done"], true);
    }

    #[tokio::test]
    async fn update_missing_is_404() {
        let res = app()
            .oneshot(json_request("PUT", "/todos/7", serde_json::json!({"title": "x"})))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn delete_then_gone() {
        let router = app();
        router
            .clone()
            .oneshot(json_request("POST", "/todos", serde_json::json!({"title": "temp"})))
            .await
            .unwrap();
        let res = router.clone().oneshot(delete_req("/todos/1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let res = router.clone().oneshot(get("/todos/1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let res = router.clone().oneshot(delete_req("/todos/1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn ids_are_not_reused_after_delete() {
        let router = app();
        router
            .clone()
            .oneshot(json_request("POST", "/todos", serde_json::json!({"title": "a"})))
            .await
            .unwrap();
        router.clone().oneshot(delete_req("/todos/1")).await.unwrap();
        let res = router
            .clone()
            .oneshot(json_request("POST", "/todos", serde_json::json!({"title": "b"})))
            .await
            .unwrap();
        let v = body_json(res).await;
        assert_eq!(v["id"], 2);
    }

    #[tokio::test]
    async fn non_numeric_id_is_400() {
        let res = app().oneshot(get("/todos/abc")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }
