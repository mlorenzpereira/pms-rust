#[derive(Debug, Clone, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    pub timeout_secs: u32,
}

#[derive(Debug, Clone, Default)]
pub struct RequestBuilder {
    method: Option<String>,
    url: Option<String>,
    headers: Vec<(String, String)>,
    body: Option<String>,
    timeout_secs: Option<u32>,
}

impl RequestBuilder {
    pub fn new() -> Self {
        todo!()
    }

    pub fn method(self, m: &str) -> Self {
        todo!()
    }

    pub fn url(self, u: &str) -> Self {
        todo!()
    }

    pub fn header(self, key: &str, value: &str) -> Self {
        todo!()
    }

    pub fn body(self, b: &str) -> Self {
        todo!()
    }

    pub fn timeout(self, secs: u32) -> Self {
        todo!()
    }

    pub fn build(self) -> Result<HttpRequest, String> {
        todo!()
    }
}
