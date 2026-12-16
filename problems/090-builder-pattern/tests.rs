    #[test]
    fn builds_default_get() {
        let r = RequestBuilder::new().url("https://example.com").build().unwrap();
        assert_eq!(r.method, "GET");
        assert_eq!(r.timeout_secs, 30);
        assert_eq!(r.body, None);
        assert!(r.headers.is_empty());
    }

    #[test]
    fn builds_post_with_body_and_headers() {
        let r = RequestBuilder::new()
            .method("post")
            .url("http://localhost:8080/api")
            .header("Content-Type", "application/json")
            .body("{}")
            .timeout(5)
            .build()
            .unwrap();
        assert_eq!(r.method, "POST");
        assert_eq!(r.url, "http://localhost:8080/api");
        assert_eq!(r.headers, vec![("Content-Type".to_string(), "application/json".to_string())]);
        assert_eq!(r.body, Some("{}".to_string()));
        assert_eq!(r.timeout_secs, 5);
    }

    #[test]
    fn missing_url_is_error() {
        assert!(RequestBuilder::new().build().is_err());
    }

    #[test]
    fn rejects_bad_scheme() {
        assert!(RequestBuilder::new().url("ftp://example.com").build().is_err());
    }

    #[test]
    fn get_with_body_is_error() {
        assert!(RequestBuilder::new().url("https://x.io").body("hi").build().is_err());
    }

    #[test]
    fn rejects_zero_timeout_and_unknown_method() {
        assert!(RequestBuilder::new().url("https://x.io").timeout(0).build().is_err());
        assert!(RequestBuilder::new().url("https://x.io").method("TRACE").build().is_err());
    }

    #[test]
    fn headers_keep_insertion_order() {
        let r = RequestBuilder::new()
            .url("https://x.io")
            .header("a", "1")
            .header("b", "2")
            .build()
            .unwrap();
        assert_eq!(
            r.headers,
            vec![("a".to_string(), "1".to_string()), ("b".to_string(), "2".to_string())]
        );
    }
