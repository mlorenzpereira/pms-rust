    #[tokio::test]
    async fn me_returns_user_for_valid_token() {
        let req = Request::builder()
            .uri("/me")
            .header(header::AUTHORIZATION, "Bearer tok-alice")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            body_json(res).await,
            serde_json::json!({"name": "alice", "role": "user"})
        );
    }

    #[tokio::test]
    async fn me_reports_admin_role() {
        let req = Request::builder()
            .uri("/me")
            .header(header::AUTHORIZATION, "Bearer tok-root")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_json(res).await;
        assert_eq!(body["role"], "admin");
        assert_eq!(body["name"], "root");
    }

    #[tokio::test]
    async fn missing_header_is_401_json() {
        let res = app().oneshot(get("/me")).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        let body = body_json(res).await;
        assert_eq!(body["error"], "missing or malformed token");
    }

    #[tokio::test]
    async fn non_bearer_scheme_is_401() {
        let req = Request::builder()
            .uri("/me")
            .header(header::AUTHORIZATION, "Basic tok-alice")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        let body = body_json(res).await;
        assert_eq!(body["error"], "missing or malformed token");
    }

    #[tokio::test]
    async fn unknown_token_is_401_invalid() {
        let req = Request::builder()
            .uri("/me")
            .header(header::AUTHORIZATION, "Bearer nope")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        let body = body_json(res).await;
        assert_eq!(body["error"], "invalid token");
    }

    #[tokio::test]
    async fn admin_route_forbidden_for_normal_user() {
        let req = Request::builder()
            .uri("/admin")
            .header(header::AUTHORIZATION, "Bearer tok-alice")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
        let body = body_json(res).await;
        assert_eq!(body["error"], "forbidden");
    }

    #[tokio::test]
    async fn admin_route_allowed_for_admin() {
        let req = Request::builder()
            .uri("/admin")
            .header(header::AUTHORIZATION, "Bearer tok-root")
            .body(Body::empty())
            .unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_json(res).await;
        assert_eq!(body["message"], "welcome, root");
    }

    #[tokio::test]
    async fn admin_route_without_token_is_401_not_403() {
        let res = app().oneshot(get("/admin")).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }
