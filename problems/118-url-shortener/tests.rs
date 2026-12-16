    #[tokio::test]
    async fn shorten_returns_201_and_code() {
        let svc = app();
        let req = json_request(
            "POST",
            "/shorten",
            serde_json::json!({"url": "https://example.com/a"}),
        );
        let res = svc.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let body = body_json(res).await;
        assert_eq!(body["code"], "1");
        assert_eq!(body["url"], "https://example.com/a");
    }

    #[tokio::test]
    async fn same_url_returns_same_code_with_200() {
        let svc = app();
        let first = svc
            .clone()
            .oneshot(json_request("POST", "/shorten", serde_json::json!({"url": "https://example.com/a"})))
            .await
            .unwrap();
        assert_eq!(first.status(), StatusCode::CREATED);
        let first_code = body_json(first).await["code"].clone();

        let second = svc
            .clone()
            .oneshot(json_request("POST", "/shorten", serde_json::json!({"url": "https://example.com/a"})))
            .await
            .unwrap();
        assert_eq!(second.status(), StatusCode::OK);
        let second_body = body_json(second).await;
        assert_eq!(second_body["code"], first_code);
    }

    #[tokio::test]
    async fn different_urls_get_different_codes() {
        let svc = app();
        let a = svc
            .clone()
            .oneshot(json_request("POST", "/shorten", serde_json::json!({"url": "https://a.example"})))
            .await
            .unwrap();
        let b = svc
            .clone()
            .oneshot(json_request("POST", "/shorten", serde_json::json!({"url": "https://b.example"})))
            .await
            .unwrap();
        assert_eq!(body_json(a).await["code"], "1");
        assert_eq!(body_json(b).await["code"], "2");
    }

    #[tokio::test]
    async fn invalid_url_is_422() {
        let svc = app();
        for bad in ["ftp://example.com", "not a url", "http://has space.com"] {
            let res = svc
                .clone()
                .oneshot(json_request("POST", "/shorten", serde_json::json!({"url": bad})))
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "for {bad}");
            let body = body_json(res).await;
            assert_eq!(body["error"], "invalid url");
        }
    }

    #[tokio::test]
    async fn redirect_is_307_with_location() {
        let svc = app();
        svc.clone()
            .oneshot(json_request("POST", "/shorten", serde_json::json!({"url": "https://example.com/a"})))
            .await
            .unwrap();
        let res = svc.clone().oneshot(get("/1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(
            res.headers().get(header::LOCATION).unwrap().to_str().unwrap(),
            "https://example.com/a"
        );
    }

    #[tokio::test]
    async fn unknown_code_is_404() {
        let res = app().oneshot(get("/999")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn stats_counts_hits() {
        let svc = app();
        svc.clone()
            .oneshot(json_request("POST", "/shorten", serde_json::json!({"url": "https://example.com/a"})))
            .await
            .unwrap();
        for _ in 0..2 {
            let res = svc.clone().oneshot(get("/1")).await.unwrap();
            assert_eq!(res.status(), StatusCode::TEMPORARY_REDIRECT);
        }
        let res = svc.clone().oneshot(get("/stats/1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_json(res).await;
        assert_eq!(body["hits"], 2);
        assert_eq!(body["url"], "https://example.com/a");
    }

    #[tokio::test]
    async fn stats_unknown_code_is_404() {
        let res = app().oneshot(get("/stats/nope")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
