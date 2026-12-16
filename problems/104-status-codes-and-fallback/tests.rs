    #[tokio::test]
    async fn teapot_is_418() {
        let res = app().oneshot(get("/teapot")).await.unwrap();
        assert_eq!(res.status(), StatusCode::IM_A_TEAPOT);
        assert_eq!(body_string(res).await, "I'm a teapot");
    }

    #[tokio::test]
    async fn created_is_201() {
        let res = app().oneshot(get("/created")).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        assert_eq!(body_string(res).await, "created");
    }

    #[tokio::test]
    async fn empty_is_204_with_no_body() {
        let res = app().oneshot(get("/empty")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        assert_eq!(body_string(res).await, "");
    }

    #[tokio::test]
    async fn status_from_path() {
        let res = app().oneshot(get("/status/503")).await.unwrap();
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body_string(res).await, "status 503");
    }

    #[tokio::test]
    async fn out_of_range_status_is_400() {
        let res = app().oneshot(get("/status/1000")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn non_numeric_status_is_400() {
        let res = app().oneshot(get("/status/abc")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn fallback_returns_custom_404() {
        let res = app().oneshot(get("/nope")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_string(res).await, "no such page: /nope");
    }

    #[tokio::test]
    async fn fallback_shows_deep_path() {
        let res = app().oneshot(get("/a/b/c")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_string(res).await, "no such page: /a/b/c");
    }
