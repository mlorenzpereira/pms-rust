    #[tokio::test]
    async fn user_id_is_read_from_path() {
        let res = app().oneshot(get("/users/42")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "user 42");
    }

    #[tokio::test]
    async fn two_captures_come_in_order() {
        let res = app().oneshot(get("/users/7/posts/9")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "user 7 post 9");
    }

    #[tokio::test]
    async fn sum_of_path_segments() {
        let res = app().oneshot(get("/add/2/40")).await.unwrap();
        assert_eq!(body_string(res).await, "42");
    }

    #[tokio::test]
    async fn negative_numbers_work_for_i64() {
        let res = app().oneshot(get("/add/-5/3")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "-2");
    }

    #[tokio::test]
    async fn non_numeric_id_is_400() {
        let res = app().oneshot(get("/users/abc")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn negative_u32_is_400() {
        let res = app().oneshot(get("/users/-1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn bad_segment_in_sum_is_400() {
        let res = app().oneshot(get("/add/1/x")).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn missing_segment_is_404() {
        let res = app().oneshot(get("/add/1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
