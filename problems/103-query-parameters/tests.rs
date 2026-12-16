    #[tokio::test]
    async fn greet_defaults_to_stranger() {
        let res = app().oneshot(get("/greet")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "Hello, stranger.");
    }

    #[tokio::test]
    async fn greet_uses_name_param() {
        let res = app().oneshot(get("/greet?name=Ada")).await.unwrap();
        assert_eq!(body_string(res).await, "Hello, Ada.");
    }

    #[tokio::test]
    async fn excited_true_adds_bang() {
        let res = app().oneshot(get("/greet?name=Ada&excited=true")).await.unwrap();
        assert_eq!(body_string(res).await, "Hello, Ada!");
    }

    #[tokio::test]
    async fn percent_encoded_names_are_decoded() {
        let res = app().oneshot(get("/greet?name=Jo%20Doe")).await.unwrap();
        assert_eq!(body_string(res).await, "Hello, Jo Doe.");
    }

    #[tokio::test]
    async fn bad_bool_is_400() {
        let res = app().oneshot(get("/greet?excited=maybe")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn search_with_page() {
        let res = app().oneshot(get("/search?q=rust&page=2")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "q=rust page=2");
    }

    #[tokio::test]
    async fn search_page_defaults_to_one() {
        let res = app().oneshot(get("/search?q=rust")).await.unwrap();
        assert_eq!(body_string(res).await, "q=rust page=1");
    }

    #[tokio::test]
    async fn search_missing_required_q_is_400() {
        let res = app().oneshot(get("/search?page=2")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }
