use common::HttpRequest;

/// Check if a request matches the search query
/// Searches across: method, path, query params, headers (keys and values), body
pub fn matches_search(request: &HttpRequest, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }

    let query_lower = query.to_lowercase();

    // Search in method
    if request.method.to_lowercase().contains(&query_lower) {
        return true;
    }

    // Search in path
    if request.path.to_lowercase().contains(&query_lower) {
        return true;
    }

    // Search in query params
    if let Some(ref q) = request.query {
        if q.to_lowercase().contains(&query_lower) {
            return true;
        }
    }

    // Search in headers (both keys and values)
    for (key, value) in &request.headers {
        if key.to_lowercase().contains(&query_lower) || value.to_lowercase().contains(&query_lower)
        {
            return true;
        }
    }

    // Search in body
    if let Some(ref body) = request.body {
        if body.to_lowercase().contains(&query_lower) {
            return true;
        }
    }

    false
}

/// Check if a request matches the method filter
pub fn matches_method_filter(request: &HttpRequest, filter_method: &Option<String>) -> bool {
    match filter_method {
        None => true,
        Some(method) => request.method.eq_ignore_ascii_case(method),
    }
}

/// Check if a request matches the "has body" filter
pub fn matches_has_body_filter(request: &HttpRequest, filter_has_body: &Option<bool>) -> bool {
    match filter_has_body {
        None => true,
        Some(true) => request.body.is_some() && !request.body.as_ref().unwrap().is_empty(),
        Some(false) => request.body.is_none() || request.body.as_ref().unwrap().is_empty(),
    }
}

/// Check if a request matches the "has query" filter
pub fn matches_has_query_filter(request: &HttpRequest, filter_has_query: &Option<bool>) -> bool {
    match filter_has_query {
        None => true,
        Some(true) => request.query.is_some() && !request.query.as_ref().unwrap().is_empty(),
        Some(false) => request.query.is_none() || request.query.as_ref().unwrap().is_empty(),
    }
}

/// Apply all filters to a request
pub fn apply_filters(
    request: &HttpRequest,
    search_query: &str,
    filter_method: &Option<String>,
    filter_has_body: &Option<bool>,
    filter_has_query: &Option<bool>,
) -> bool {
    matches_search(request, search_query)
        && matches_method_filter(request, filter_method)
        && matches_has_body_filter(request, filter_has_body)
        && matches_has_query_filter(request, filter_has_query)
}
