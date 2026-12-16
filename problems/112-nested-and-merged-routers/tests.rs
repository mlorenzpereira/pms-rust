    #[tokio::test]
    async fn health_returns_ok() {
        let res = app().oneshot(get("/health")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "ok");
    }

    #[tokio::test]
    async fn users_list_is_nested_under_api_v1() {
        let res = app().oneshot(get("/api/v1/users")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        let users = v.as_array().unwrap();
        assert_eq!(users.len(), 2);
        assert_eq!(users[0]["name"], "Ada");
    }

    #[tokio::test]
    async fn get_user_by_id() {
        let res = app().oneshot(get("/api/v1/users/2")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        assert_eq!(v["name"], "Linus");
    }

    #[tokio::test]
    async fn unknown_user_is_404() {
        let res = app().oneshot(get("/api/v1/users/99")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn merged_posts_router_is_served() {
        let res = app().oneshot(get("/api/v1/posts")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let v = body_json(res).await;
        let titles: Vec<&str> = v
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, vec!["Hello", "Ownership"]);
    }

    #[tokio::test]
    async fn users_without_prefix_is_404() {
        let res = app().oneshot(get("/users")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn health_is_not_nested() {
        let res = app().oneshot(get("/api/v1/health")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn post_to_users_is_405() {
        let res = app()
            .oneshot(json_request("POST", "/api/v1/users", serde_json::json!({})))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
