    #[tokio::test]
    async fn public_route_gets_generated_request_id() {
        let res = app().oneshot(get("/public")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let id = res
            .headers()
            .get("x-request-id")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(id.starts_with("req-"));
        assert_eq!(body_string(res).await, "public");
    }

    #[tokio::test]
    async fn incoming_request_id_is_echoed() {
        let req = Request::builder()
            .uri("/public")
            .header("x-request-id", "abc-123")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(
            res.headers().get("x-request-id").unwrap().to_str().unwrap(),
            "abc-123"
        );
    }

    #[tokio::test]
    async fn response_time_header_ends_with_ms() {
        let res = app().oneshot(get("/public")).await.unwrap();
        let t = res
            .headers()
            .get("x-response-time")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(t.ends_with("ms"), "got {t}");
    }

    #[tokio::test]
    async fn secret_without_key_is_401_and_handler_not_run() {
        let res = app().oneshot(get("/secret")).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(body_string(res).await, "unauthorized");
    }

    #[tokio::test]
    async fn secret_with_key_is_200() {
        let req = Request::builder()
            .uri("/secret")
            .header("x-api-key", "letmein")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "top secret");
    }

    #[tokio::test]
    async fn rejected_request_still_gets_request_id() {
        let req = Request::builder()
            .uri("/secret")
            .header("x-api-key", "wrong")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert!(res.headers().get("x-request-id").is_some());
    }

    #[tokio::test]
    async fn public_route_does_not_need_key() {
        let req = Request::builder()
            .uri("/public")
            .header("x-api-key", "whatever")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn unknown_route_is_404() {
        let res = app().oneshot(get("/nope")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
