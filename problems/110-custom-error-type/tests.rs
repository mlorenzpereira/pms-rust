    #[tokio::test]
    async fn get_existing_item() {
        let res = app().oneshot(get("/items/1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        assert_eq!(v["id"], 1);
        assert_eq!(v["name"], "apple");
    }

    #[tokio::test]
    async fn second_item_is_banana() {
        let res = app().oneshot(get("/items/2")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(v["name"], "banana");
    }

    #[tokio::test]
    async fn missing_item_is_404_with_json_error() {
        let res = app().oneshot(get("/items/9")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let v = body_json(res).await;
        assert_eq!(v["error"], "item 9 not found");
    }

    #[tokio::test]
    async fn error_responses_are_json() {
        let res = app().oneshot(get("/items/9")).await.unwrap();
        let content_type = res.headers().get(header::CONTENT_TYPE).unwrap().to_str().unwrap();
        assert!(content_type.contains("application/json"));
    }

    #[tokio::test]
    async fn divide_returns_quotient() {
        let res = app()
            .oneshot(json_request("POST", "/divide", serde_json::json!({"a": 10, "b": 3})))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        assert_eq!(v["quotient"], 3);
    }

    #[tokio::test]
    async fn divide_negative_truncates_toward_zero() {
        let res = app()
            .oneshot(json_request("POST", "/divide", serde_json::json!({"a": -7, "b": 2})))
            .await
            .unwrap();
        let v = body_json(res).await;
        assert_eq!(v["quotient"], -3);
    }

    #[tokio::test]
    async fn divide_by_zero_is_400_with_message() {
        let res = app()
            .oneshot(json_request("POST", "/divide", serde_json::json!({"a": 1, "b": 0})))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        let v = body_json(res).await;
        assert_eq!(v["error"], "division by zero");
    }
