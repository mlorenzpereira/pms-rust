    #[tokio::test]
    async fn get_lists_resource() {
        let res = app().oneshot(get("/resource")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "list");
    }

    #[tokio::test]
    async fn post_creates_resource() {
        let req = Request::builder().method(Method::POST).uri("/resource").body(Body::empty()).unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        assert_eq!(body_string(res).await, "created");
    }

    #[tokio::test]
    async fn put_replaces_resource() {
        let req = Request::builder().method(Method::PUT).uri("/resource").body(Body::empty()).unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "replaced");
    }

    #[tokio::test]
    async fn delete_returns_no_content() {
        let req = Request::builder().method(Method::DELETE).uri("/resource").body(Body::empty()).unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        assert_eq!(body_string(res).await, "");
    }

    #[tokio::test]
    async fn unsupported_method_is_405() {
        let req = Request::builder().method(Method::PATCH).uri("/resource").body(Body::empty()).unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn echo_method_reports_get() {
        let res = app().oneshot(get("/echo-method")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "GET");
    }

    #[tokio::test]
    async fn echo_method_accepts_any_method() {
        let req = Request::builder().method(Method::PATCH).uri("/echo-method").body(Body::empty()).unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(body_string(res).await, "PATCH");
    }

    #[tokio::test]
    async fn unknown_path_is_404() {
        let res = app().oneshot(get("/other")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
