-- Create users table
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    username VARCHAR(255) UNIQUE NOT NULL,
    email VARCHAR(255),
    name VARCHAR(255),
    password_hash VARCHAR(255),
    auth_provider VARCHAR(50) NOT NULL DEFAULT 'local',
    external_subject VARCHAR(255),
    last_login_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create subdomains table
CREATE TABLE IF NOT EXISTS subdomains (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    subdomain VARCHAR(255) UNIQUE NOT NULL,
    response_status_code INTEGER NOT NULL DEFAULT 200,
    response_headers JSONB NOT NULL DEFAULT '{}',
    response_body TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create http_requests table
CREATE TABLE IF NOT EXISTS http_requests (
    id UUID PRIMARY KEY,
    subdomain_id UUID NOT NULL REFERENCES subdomains(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    method VARCHAR(10) NOT NULL,
    path TEXT NOT NULL,
    query TEXT,
    headers JSONB NOT NULL DEFAULT '{}',
    body TEXT,
    cookies JSONB NOT NULL DEFAULT '{}'
);

-- Create indexes
CREATE INDEX IF NOT EXISTS idx_subdomains_user_id ON subdomains(user_id);
CREATE INDEX IF NOT EXISTS idx_http_requests_subdomain_id ON http_requests(subdomain_id);
CREATE INDEX IF NOT EXISTS idx_http_requests_created_at ON http_requests(created_at);
CREATE INDEX IF NOT EXISTS idx_http_requests_method ON http_requests(method);
CREATE INDEX IF NOT EXISTS idx_users_external_subject ON users(external_subject);
CREATE INDEX IF NOT EXISTS idx_users_last_login_at ON users(last_login_at);

-- Create unique constraint on (auth_provider, external_subject) to prevent duplicate external users
CREATE UNIQUE INDEX IF NOT EXISTS idx_users_provider_subject ON users(auth_provider, external_subject) 
WHERE external_subject IS NOT NULL;
