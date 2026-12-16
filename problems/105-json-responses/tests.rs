    #[tokio::test]
    async fn health_returns_renamed_json() {
        let res = app().oneshot(get("/health")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_json(res).await, serde_json::json!({"status": "ok", "serviceName": "pms-axum"}));
    }

    #[tokio::test]
    async fn json_responses_have_json_content_type() {
        let res = app().oneshot(get("/health")).await.unwrap();
        assert_eq!(res.headers().get(header::CONTENT_TYPE).unwrap(), "application/json");
    }

    #[tokio::test]
    async fn items_list_is_an_array() {
        let res = app().oneshot(get("/items")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        assert!(v.is_array());
        assert_eq!(v.as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn items_use_camel_case_keys() {
        let res = app().oneshot(get("/items")).await.unwrap();
        let v = body_json(res).await;
        assert_eq!(v[0]["priceCents"], 450);
        assert_eq!(v[0]["name"], "Notebook");
    }

    #[tokio::test]
    async fn single_item_by_id() {
        let res = app().oneshot(get("/items/2")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_json(res).await, serde_json::json!({"id": 2, "name": "Pen", "priceCents": 120}));
    }

    #[tokio::test]
    async fn missing_item_is_404() {
        let res = app().oneshot(get("/items/9")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn non_numeric_item_id_is_400() {
        let res = app().oneshot(get("/items/abc")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }
