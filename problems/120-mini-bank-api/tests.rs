    fn acc(id: &str, owner: &str, balance: i64) -> Request<Body> {
        json_request(
            "POST",
            "/accounts",
            serde_json::json!({"id": id, "owner": owner, "balance": balance}),
        )
    }

    #[tokio::test]
    async fn create_then_fetch_account() {
        let svc = app();
        let res = svc.clone().oneshot(acc("acc1", "Ann", 100)).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let body = body_json(res).await;
        assert_eq!(body["id"], "acc1");
        assert_eq!(body["owner"], "Ann");
        assert_eq!(body["balance"], 100);

        let res = svc.clone().oneshot(get("/accounts/acc1")).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_json(res).await["balance"], 100);

        let res = svc.clone().oneshot(acc("acc1", "Bob", 5)).await.unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
        assert!(body_json(res).await["error"].is_string());
    }

    #[tokio::test]
    async fn invalid_account_is_422() {
        let svc = app();
        let negative = svc.clone().oneshot(acc("acc1", "Ann", -5)).await.unwrap();
        assert_eq!(negative.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let no_owner = svc.clone().oneshot(acc("acc2", "  ", 5)).await.unwrap();
        assert_eq!(no_owner.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn transfer_moves_money_and_returns_201() {
        let svc = app();
        svc.clone().oneshot(acc("acc1", "Ann", 100)).await.unwrap();
        svc.clone().oneshot(acc("acc2", "Bob", 50)).await.unwrap();
        let req = json_request(
            "POST",
            "/transfers",
            serde_json::json!({"transfer_id": "t1", "from": "acc1", "to": "acc2", "amount": 30}),
        );
        let res = svc.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let body = body_json(res).await;
        assert_eq!(body["from_balance"], 70);
        assert_eq!(body["to_balance"], 80);

        let res = svc.clone().oneshot(get("/accounts/acc2")).await.unwrap();
        assert_eq!(body_json(res).await["balance"], 80);
    }

    #[tokio::test]
    async fn insufficient_funds_is_409_and_nothing_moves() {
        let svc = app();
        svc.clone().oneshot(acc("acc1", "Ann", 100)).await.unwrap();
        svc.clone().oneshot(acc("acc2", "Bob", 50)).await.unwrap();
        let req = json_request(
            "POST",
            "/transfers",
            serde_json::json!({"transfer_id": "t1", "from": "acc1", "to": "acc2", "amount": 500}),
        );
        let res = svc.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
        let res = svc.clone().oneshot(get("/accounts/acc1")).await.unwrap();
        assert_eq!(body_json(res).await["balance"], 100);
        let res = svc.clone().oneshot(get("/accounts/acc2")).await.unwrap();
        assert_eq!(body_json(res).await["balance"], 50);
    }

    #[tokio::test]
    async fn unknown_accounts_are_404_and_atomic() {
        let svc = app();
        svc.clone().oneshot(acc("acc1", "Ann", 100)).await.unwrap();
        let res = svc.clone().oneshot(get("/accounts/ghost")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let req = json_request(
            "POST",
            "/transfers",
            serde_json::json!({"transfer_id": "t9", "from": "acc1", "to": "ghost", "amount": 10}),
        );
        let res = svc.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let res = svc.clone().oneshot(get("/accounts/acc1")).await.unwrap();
        assert_eq!(body_json(res).await["balance"], 100);
    }

    #[tokio::test]
    async fn replayed_transfer_is_idempotent() {
        let svc = app();
        svc.clone().oneshot(acc("acc1", "Ann", 100)).await.unwrap();
        svc.clone().oneshot(acc("acc2", "Bob", 50)).await.unwrap();
        let payload = serde_json::json!({"transfer_id": "t1", "from": "acc1", "to": "acc2", "amount": 30});
        let first = svc
            .clone()
            .oneshot(json_request("POST", "/transfers", payload.clone()))
            .await
            .unwrap();
        assert_eq!(first.status(), StatusCode::CREATED);
        let first_body = body_json(first).await;

        let second = svc
            .clone()
            .oneshot(json_request("POST", "/transfers", payload))
            .await
            .unwrap();
        assert_eq!(second.status(), StatusCode::OK);
        assert_eq!(body_json(second).await, first_body);

        let res = svc.clone().oneshot(get("/accounts/acc1")).await.unwrap();
        assert_eq!(body_json(res).await["balance"], 70);
    }

    #[tokio::test]
    async fn reused_transfer_id_with_new_payload_is_409() {
        let svc = app();
        svc.clone().oneshot(acc("acc1", "Ann", 100)).await.unwrap();
        svc.clone().oneshot(acc("acc2", "Bob", 50)).await.unwrap();
        svc.clone()
            .oneshot(json_request(
                "POST",
                "/transfers",
                serde_json::json!({"transfer_id": "t1", "from": "acc1", "to": "acc2", "amount": 30}),
            ))
            .await
            .unwrap();
        let res = svc
            .clone()
            .oneshot(json_request(
                "POST",
                "/transfers",
                serde_json::json!({"transfer_id": "t1", "from": "acc1", "to": "acc2", "amount": 31}),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn invalid_transfer_is_422() {
        let svc = app();
        svc.clone().oneshot(acc("acc1", "Ann", 100)).await.unwrap();
        svc.clone().oneshot(acc("acc2", "Bob", 50)).await.unwrap();
        let zero = svc
            .clone()
            .oneshot(json_request(
                "POST",
                "/transfers",
                serde_json::json!({"transfer_id": "t1", "from": "acc1", "to": "acc2", "amount": 0}),
            ))
            .await
            .unwrap();
        assert_eq!(zero.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let same = svc
            .clone()
            .oneshot(json_request(
                "POST",
                "/transfers",
                serde_json::json!({"transfer_id": "t2", "from": "acc1", "to": "acc1", "amount": 5}),
            ))
            .await
            .unwrap();
        assert_eq!(same.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
