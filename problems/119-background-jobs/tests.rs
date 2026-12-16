    #[tokio::test]
    async fn create_returns_202_with_id() {
        let svc = app();
        let req = json_request("POST", "/jobs", serde_json::json!({"kind": "sum", "n": 10}));
        let res = svc.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::ACCEPTED);
        let body = body_json(res).await;
        assert_eq!(body["id"], 1);
        let status = body["status"].as_str().unwrap();
        assert!(status == "pending" || status == "done");
    }

    #[tokio::test]
    async fn sum_job_finishes_with_result() {
        let svc = app();
        let req = json_request("POST", "/jobs", serde_json::json!({"kind": "sum", "n": 10}));
        svc.clone().oneshot(req).await.unwrap();
        let mut last = serde_json::Value::Null;
        for _ in 0..200 {
            let res = svc.clone().oneshot(get("/jobs/1")).await.unwrap();
            last = body_json(res).await;
            if last["status"] == "done" {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        assert_eq!(last["status"], "done");
        assert_eq!(last["result"], 55);
    }

    #[tokio::test]
    async fn reverse_job_finishes_with_reversed_text() {
        let svc = app();
        let req = json_request("POST", "/jobs", serde_json::json!({"kind": "reverse", "text": "abc"}));
        svc.clone().oneshot(req).await.unwrap();
        let mut last = serde_json::Value::Null;
        for _ in 0..200 {
            let res = svc.clone().oneshot(get("/jobs/1")).await.unwrap();
            last = body_json(res).await;
            if last["status"] == "done" {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        assert_eq!(last["status"], "done");
        assert_eq!(last["result"], "cba");
    }

    #[tokio::test]
    async fn ids_increase_per_job() {
        let svc = app();
        let a = svc
            .clone()
            .oneshot(json_request("POST", "/jobs", serde_json::json!({"kind": "sum", "n": 1})))
            .await
            .unwrap();
        let b = svc
            .clone()
            .oneshot(json_request("POST", "/jobs", serde_json::json!({"kind": "sum", "n": 2})))
            .await
            .unwrap();
        assert_eq!(body_json(a).await["id"], 1);
        assert_eq!(body_json(b).await["id"], 2);
    }

    #[tokio::test]
    async fn unknown_kind_is_422() {
        let req = json_request("POST", "/jobs", serde_json::json!({"kind": "nope"}));
        let res = app().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn sum_needs_reasonable_n() {
        let svc = app();
        let missing = svc
            .clone()
            .oneshot(json_request("POST", "/jobs", serde_json::json!({"kind": "sum"})))
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let huge = svc
            .clone()
            .oneshot(json_request("POST", "/jobs", serde_json::json!({"kind": "sum", "n": 5000000})))
            .await
            .unwrap();
        assert_eq!(huge.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn unknown_job_is_404() {
        let res = app().oneshot(get("/jobs/99")).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
