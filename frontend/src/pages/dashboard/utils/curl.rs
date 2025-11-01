use common::HttpRequest;

/// Escape single quotes in strings for shell safety
fn escape_single_quote(s: &str) -> String {
    s.replace('\'', "'\\''")
}

/// Generate a cURL command from an HTTP request
pub fn generate_curl_command(request: &HttpRequest, base_url: &str) -> String {
    let mut curl = String::from("curl");

    // Add method if not GET
    if request.method != "GET" {
        curl.push_str(&format!(" -X {}", request.method));
    }

    // Build full URL
    let mut url = format!("{}{}", base_url, request.path);
    if let Some(query) = &request.query {
        url.push('?');
        url.push_str(query);
    }
    curl.push_str(&format!(" '{}'", url));

    // Add headers
    for (key, value) in &request.headers {
        // Skip some headers that curl adds automatically or are not useful
        let key_lower = key.to_lowercase();
        if key_lower == "host" || key_lower == "content-length" {
            continue;
        }
        curl.push_str(&format!(
            " -H '{}: {}'",
            escape_single_quote(key),
            escape_single_quote(value)
        ));
    }

    // Add cookies if present
    if !request.cookies.is_empty() {
        let cookie_str = request
            .cookies
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("; ");
        curl.push_str(&format!(
            " -H 'Cookie: {}'",
            escape_single_quote(&cookie_str)
        ));
    }

    // Add body if present
    if let Some(body) = &request.body {
        if !body.is_empty() {
            curl.push_str(&format!(" -d '{}'", escape_single_quote(body)));
        }
    }

    curl
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use std::collections::HashMap;
    use uuid::Uuid;

    #[test]
    fn test_simple_get_request() {
        let request = HttpRequest {
            id: Uuid::new_v4(),
            subdomain_id: Uuid::new_v4(),
            created_at: Utc::now(),
            method: "GET".to_string(),
            path: "/api/users".to_string(),
            query: None,
            headers: HashMap::new(),
            body: None,
            cookies: HashMap::new(),
        };

        let curl = generate_curl_command(&request, "https://example.com");
        assert_eq!(curl, "curl 'https://example.com/api/users'");
    }

    #[test]
    fn test_post_with_body() {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "application/json".to_string());

        let request = HttpRequest {
            id: Uuid::new_v4(),
            subdomain_id: Uuid::new_v4(),
            created_at: Utc::now(),
            method: "POST".to_string(),
            path: "/api/users".to_string(),
            query: None,
            headers,
            body: Some(r#"{"name":"John"}"#.to_string()),
            cookies: HashMap::new(),
        };

        let curl = generate_curl_command(&request, "https://example.com");
        assert!(curl.contains("-X POST"));
        assert!(curl.contains("-H 'Content-Type: application/json'"));
        assert!(curl.contains(r#"-d '{"name":"John"}'"#));
    }

    #[test]
    fn test_with_query_params() {
        let request = HttpRequest {
            id: Uuid::new_v4(),
            subdomain_id: Uuid::new_v4(),
            created_at: Utc::now(),
            method: "GET".to_string(),
            path: "/api/users".to_string(),
            query: Some("page=1&limit=10".to_string()),
            headers: HashMap::new(),
            body: None,
            cookies: HashMap::new(),
        };

        let curl = generate_curl_command(&request, "https://example.com");
        assert_eq!(curl, "curl 'https://example.com/api/users?page=1&limit=10'");
    }
}
