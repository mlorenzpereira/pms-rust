    fn raw_json_post(uri: &str, body: &str) -> Request<Body> {
        Request::builder()
            .method(Method::POST)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    #[tokio::test]
    async fn valid_signup_is_201_without_password() {
        let res = app()
            .oneshot(json_request(
                "POST",
                "/signup",
                serde_json::json!({"username": "ada_99", "email": "ada@example.com", "password": "longenough"}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let v = body_json(res).await;
        assert_eq!(v["username"], "ada_99");
        assert_eq!(v["email"], "ada@example.com");
        assert!(v.get("password").is_none());
    }

    #[tokio::test]
    async fn password_of_exactly_eight_chars_is_ok() {
        let res = app()
            .oneshot(json_request(
                "POST",
                "/signup",
                serde_json::json!({"username": "bob", "email": "bob@example.com", "password": "12345678"}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn short_username_reports_only_username() {
        let res = app()
            .oneshot(json_request(
                "POST",
                "/signup",
                serde_json::json!({"username": "ab", "email": "ada@example.com", "password": "longenough"}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let v = body_json(res).await;
        assert!(v["errors"]["username"].is_array());
        assert!(v["errors"].get("email").is_none());
        assert!(v["errors"].get("password").is_none());
    }

    #[tokio::test]
    async fn all_invalid_fields_are_reported_together() {
        let res = app()
            .oneshot(json_request(
                "POST",
                "/signup",
                serde_json::json!({"username": "bad name!", "email": "nope", "password": "short"}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let v = body_json(res).await;
        let errors = v["errors"].as_object().unwrap();
        assert_eq!(errors.len(), 3);
        assert!(errors.contains_key("username"));
        assert!(errors.contains_key("email"));
        assert!(errors.contains_key("password"));
    }

    #[tokio::test]
    async fn domain_without_dot_is_rejected_as_email() {
        let res = app()
            .oneshot(json_request(
                "POST",
                "/signup",
                serde_json::json!({"username": "ada", "email": "ada@localhost", "password": "longenough"}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let v = body_json(res).await;
        assert!(v["errors"]["email"].is_array());
    }

    #[tokio::test]
    async fn missing_field_is_422_body_error() {
        let res = app()
            .oneshot(json_request(
                "POST",
                "/signup",
                serde_json::json!({"username": "ada", "email": "ada@example.com"}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let v = body_json(res).await;
        assert!(v["errors"]["body"].is_array());
    }

    #[tokio::test]
    async fn malformed_json_is_422_body_error() {
        let res = app()
            .oneshot(raw_json_post("/signup", "{not json"))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let v = body_json(res).await;
        assert!(v["errors"]["body"].is_array());
    }
