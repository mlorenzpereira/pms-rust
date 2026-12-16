    fn req_with_header(uri: &str, name: &str, value: &str) -> Request<Body> {
        Request::builder()
            .uri(uri)
            .header(name, value)
            .body(Body::empty())
            .unwrap()
    }

    #[tokio::test]
    async fn whoami_echoes_user_agent() {
        let res = app()
            .oneshot(req_with_header("/whoami", "user-agent", "curl/8.0"))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "curl/8.0");
    }

    #[tokio::test]
    async fn whoami_without_user_agent_is_anonymous() {
        let res = app().oneshot(get("/whoami")).await.unwrap();
        assert_eq!(body_string(res).await, "anonymous");
    }

    #[tokio::test]
    async fn whoami_sets_plain_text_and_served_by_headers() {
        let res = app().oneshot(get("/whoami")).await.unwrap();
        assert_eq!(res.headers().get("x-served-by").unwrap(), "pms");
        let ct = res.headers().get(header::CONTENT_TYPE).unwrap().to_str().unwrap();
        assert!(ct.starts_with("text/plain"));
    }

    #[tokio::test]
    async fn secure_with_valid_key_is_ok() {
        let res = app()
            .oneshot(req_with_header("/secure", "x-api-key", "secret123"))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "welcome");
    }

    #[tokio::test]
    async fn secure_without_key_is_401_with_challenge() {
        let res = app().oneshot(get("/secure")).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(res.headers().get(header::WWW_AUTHENTICATE).unwrap(), "ApiKey");
    }

    #[tokio::test]
    async fn secure_with_wrong_key_is_403() {
        let res = app()
            .oneshot(req_with_header("/secure", "x-api-key", "nope"))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }
