    #[tokio::test]
    async fn sums_numbers() {
        let res = app().oneshot(json_request("POST", "/sum", serde_json::json!({"numbers": [1, 2, 3]}))).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_json(res).await, serde_json::json!({"sum": 6, "count": 3}));
    }

    #[tokio::test]
    async fn empty_list_sums_to_zero() {
        let res = app().oneshot(json_request("POST", "/sum", serde_json::json!({"numbers": []}))).await.unwrap();
        assert_eq!(body_json(res).await, serde_json::json!({"sum": 0, "count": 0}));
    }

    #[tokio::test]
    async fn negative_numbers_are_summed() {
        let res = app().oneshot(json_request("POST", "/sum", serde_json::json!({"numbers": [-4, 10]}))).await.unwrap();
        assert_eq!(body_json(res).await, serde_json::json!({"sum": 6, "count": 2}));
    }

    #[tokio::test]
    async fn greet_reads_name_from_body() {
        let res = app().oneshot(json_request("POST", "/greet", serde_json::json!({"name": "Ada"}))).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_json(res).await, serde_json::json!({"message": "Hello, Ada!"}));
    }

    #[tokio::test]
    async fn missing_field_is_422() {
        let res = app().oneshot(json_request("POST", "/sum", serde_json::json!({}))).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn wrong_field_type_is_422() {
        let res = app().oneshot(json_request("POST", "/sum", serde_json::json!({"numbers": "x"}))).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn malformed_json_is_400() {
        let req = Request::builder()
            .method(Method::POST)
            .uri("/sum")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from("{not json"))
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn missing_content_type_is_415() {
        let req = Request::builder()
            .method(Method::POST)
            .uri("/sum")
            .body(Body::from(r#"{"numbers":[1]}"#))
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
