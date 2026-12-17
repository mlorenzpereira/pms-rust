    #[tokio::test]
    async fn root_says_hello() {
        let res = app().oneshot(get("/")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "Hello, Axum!");
    }

    #[tokio::test]
    async fn about_page() {
        let res = app().oneshot(get("/about")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "SNSoft Rust Playground axum track");
    }

    #[tokio::test]
    async fn unknown_path_is_404() {
        let res = app().oneshot(get("/nope")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn post_to_root_is_not_allowed() {
        let req = Request::builder().method(Method::POST).uri("/").body(Body::empty()).unwrap();
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
