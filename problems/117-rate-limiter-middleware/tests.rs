    #[tokio::test]
    async fn first_request_allowed_with_remaining_header() {
        let req = Request::builder()
            .uri("/data")
            .header("x-api-key", "alice")
            .body(Body::empty())
            .unwrap();
        let res = app(3).oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers().get("x-ratelimit-remaining").unwrap().to_str().unwrap(),
            "2"
        );
        assert_eq!(body_json(res).await, serde_json::json!({"ok": true}));
    }

    #[tokio::test]
    async fn remaining_counts_down() {
        let svc = app(3);
        let mut seen = Vec::new();
        for _ in 0..2 {
            let req = Request::builder()
                .uri("/data")
                .header("x-api-key", "alice")
                .body(Body::empty())
                .unwrap();
            let res = svc.clone().oneshot(req).await.unwrap();
            seen.push(
                res.headers()
                    .get("x-ratelimit-remaining")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_string(),
            );
        }
        assert_eq!(seen, vec!["2".to_string(), "1".to_string()]);
    }

    #[tokio::test]
    async fn missing_key_is_401() {
        let res = app(3).oneshot(get("/data")).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        let body = body_json(res).await;
        assert_eq!(body["error"], "missing api key");
    }

    #[tokio::test]
    async fn fourth_request_is_429_with_retry_info() {
        let svc = app(3);
        for _ in 0..3 {
            let req = Request::builder()
                .uri("/data")
                .header("x-api-key", "alice")
                .body(Body::empty())
                .unwrap();
            let res = svc.clone().oneshot(req).await.unwrap();
            assert_eq!(res.status(), StatusCode::OK);
        }
        let req = Request::builder()
            .uri("/data")
            .header("x-api-key", "alice")
            .body(Body::empty())
            .unwrap();
        let res = svc.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
        let retry = res
            .headers()
            .get(header::RETRY_AFTER)
            .unwrap()
            .to_str()
            .unwrap()
            .parse::<u64>()
            .unwrap();
        assert!((1..=60).contains(&retry));
        let body = body_json(res).await;
        assert_eq!(body["error"], "rate limit exceeded");
        assert_eq!(body["retry_after"].as_u64().unwrap(), retry);
    }

    #[tokio::test]
    async fn keys_have_separate_budgets() {
        let svc = app(1);
        let alice = Request::builder()
            .uri("/data")
            .header("x-api-key", "alice")
            .body(Body::empty())
            .unwrap();
        let res = svc.clone().oneshot(alice).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let alice_again = Request::builder()
            .uri("/data")
            .header("x-api-key", "alice")
            .body(Body::empty())
            .unwrap();
        let res = svc.clone().oneshot(alice_again).await.unwrap();
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);

        let bob = Request::builder()
            .uri("/data")
            .header("x-api-key", "bob")
            .body(Body::empty())
            .unwrap();
        let res = svc.clone().oneshot(bob).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn health_is_not_rate_limited() {
        let svc = app(1);
        for _ in 0..3 {
            let res = svc.clone().oneshot(get("/health")).await.unwrap();
            assert_eq!(res.status(), StatusCode::OK);
        }
        assert_eq!(body_string(svc.clone().oneshot(get("/health")).await.unwrap()).await, "up");
    }

    #[tokio::test]
    async fn zero_limit_blocks_immediately() {
        let req = Request::builder()
            .uri("/data")
            .header("x-api-key", "alice")
            .body(Body::empty())
            .unwrap();
        let res = app(0).oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    }
