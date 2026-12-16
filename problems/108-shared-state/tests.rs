    fn post_empty(uri: &str) -> Request<Body> {
        Request::builder()
            .method(Method::POST)
            .uri(uri)
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn first_visit_returns_one() {
        let res = app().oneshot(post_empty("/visit")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "1");
    }

    #[tokio::test]
    async fn count_starts_at_zero() {
        let res = app().oneshot(get("/count")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "0");
    }

    #[tokio::test]
    async fn visits_accumulate_across_requests() {
        let router = app();
        for _ in 0..3 {
            router.clone().oneshot(post_empty("/visit")).await.unwrap();
        }
        let res = router.clone().oneshot(get("/count")).await.unwrap();
        assert_eq!(body_string(res).await, "3");
    }

    #[tokio::test]
    async fn visit_response_reflects_latest_count() {
        let router = app();
        router.clone().oneshot(post_empty("/visit")).await.unwrap();
        let res = router.clone().oneshot(post_empty("/visit")).await.unwrap();
        assert_eq!(body_string(res).await, "2");
    }

    #[tokio::test]
    async fn count_does_not_increment() {
        let router = app();
        router.clone().oneshot(post_empty("/visit")).await.unwrap();
        router.clone().oneshot(get("/count")).await.unwrap();
        let res = router.clone().oneshot(get("/count")).await.unwrap();
        assert_eq!(body_string(res).await, "1");
    }

    #[tokio::test]
    async fn each_app_has_its_own_counter() {
        let first = app();
        first.clone().oneshot(post_empty("/visit")).await.unwrap();
        let second = app();
        let res = second.oneshot(get("/count")).await.unwrap();
        assert_eq!(body_string(res).await, "0");
    }

    #[tokio::test]
    async fn visit_requires_post() {
        let res = app().oneshot(get("/visit")).await.unwrap();
        assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
