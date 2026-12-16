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

const METHODS: [&str; 5] = ["GET", "POST", "PUT", "DELETE", "PATCH"];

impl RequestBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn method(mut self, m: &str) -> Self {
        self.method = Some(m.to_string());
        self
    }

    pub fn url(mut self, u: &str) -> Self {
        self.url = Some(u.to_string());
        self
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.push((key.to_string(), value.to_string()));
        self
    }

    pub fn body(mut self, b: &str) -> Self {
        self.body = Some(b.to_string());
        self
    }

    pub fn timeout(mut self, secs: u32) -> Self {
        self.timeout_secs = Some(secs);
        self
    }

    pub fn build(self) -> Result<HttpRequest, String> {
        let url = self.url.ok_or_else(|| "url is required".to_string())?;
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err("url must start with http:// or https://".to_string());
        }
        let method = self.method.unwrap_or_else(|| "GET".to_string()).to_uppercase();
        if !METHODS.contains(&method.as_str()) {
            return Err(format!("unsupported method: {}", method));
        }
        let timeout_secs = self.timeout_secs.unwrap_or(30);
        if timeout_secs == 0 {
            return Err("timeout must be positive".to_string());
        }
        if method == "GET" && self.body.is_some() {
            return Err("GET requests cannot have a body".to_string());
        }
        Ok(HttpRequest { method, url, headers: self.headers, body: self.body, timeout_secs })
    }
}
