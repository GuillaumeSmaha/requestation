use crate::config::AuthOidcConfig;
use openidconnect::{
    AuthenticationFlow, AuthorizationCode, ClientId, ClientSecret, CsrfToken, IssuerUrl, Nonce,
    RedirectUrl, Scope, TokenResponse,
    core::{CoreClient, CoreJsonWebKeySet, CoreProviderMetadata, CoreResponseType},
};

#[derive(Debug, thiserror::Error)]
pub enum OidcError {
    #[error("Discovery failed: {0}")]
    DiscoveryFailed(String),
    #[error("Invalid issuer URL: {0}")]
    InvalidIssuerUrl(String),
    #[error("Token exchange failed: {0}")]
    TokenExchangeFailed(String),
    #[error("Userinfo request failed: {0}")]
    UserinfoFailed(String),
}

#[derive(Debug, Clone)]
pub struct UserInfo {
    pub sub: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub preferred_username: Option<String>,
}

/// Complete OIDC authentication flow by exchanging code for token and getting user info
pub async fn authenticate_oidc(
    config: &AuthOidcConfig,
    code: &str,
    redirect_uri: &str,
) -> Result<UserInfo, OidcError> {
    let issuer_url = IssuerUrl::new(config.issuer_url.clone())
        .map_err(|e| OidcError::InvalidIssuerUrl(e.to_string()))?;

    let discovery_client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| OidcError::DiscoveryFailed(format!("Failed to create HTTP client: {}", e)))?;

    let provider_metadata = CoreProviderMetadata::discover_async(issuer_url, &discovery_client)
        .await
        .map_err(|e| OidcError::DiscoveryFailed(format!("{:?}", e)))?;

    let jwks_uri = provider_metadata.jwks_uri().url().to_string();

    let client = CoreClient::from_provider_metadata(
        provider_metadata,
        ClientId::new(config.client_id.clone()),
        Some(ClientSecret::new(config.client_secret.clone())),
    );

    let redirect_url = RedirectUrl::new(redirect_uri.to_string()).map_err(|e| {
        OidcError::TokenExchangeFailed(format!("Invalid redirect URI '{}': {}", redirect_uri, e))
    })?;

    let token_client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(|e| {
            OidcError::TokenExchangeFailed(format!("Failed to create token HTTP client: {}", e))
        })?;
    let token_response = client
        .exchange_code(AuthorizationCode::new(code.to_string()))
        .map_err(|e| OidcError::TokenExchangeFailed(format!("{:?}", e)))?
        .set_redirect_uri(std::borrow::Cow::Owned(redirect_url))
        .request_async(&token_client)
        .await
        .map_err(|e| OidcError::TokenExchangeFailed(format!("{:?}", e)))?;

    let id_token = token_response
        .id_token()
        .ok_or_else(|| OidcError::UserinfoFailed("No ID token in response".to_string()))?;

    // Fetch and validate JWKS
    tracing::debug!("JWKS URI: {}", jwks_uri);

    let jwks_response = token_client
        .get(&jwks_uri)
        .send()
        .await
        .map_err(|e| OidcError::UserinfoFailed(format!("Failed to fetch JWKS: {:?}", e)))?;

    let jwks_text = jwks_response
        .text()
        .await
        .map_err(|e| OidcError::UserinfoFailed(format!("Failed to read JWKS response: {:?}", e)))?;

    let _jwks: CoreJsonWebKeySet = serde_json::from_str(&jwks_text)
        .map_err(|e| OidcError::UserinfoFailed(format!("Failed to parse JWKS: {:?}", e)))?;
    let id_token_verifier = client
        .id_token_verifier()
        .set_other_audience_verifier_fn(|_| true)
        .require_audience_match(false);

    let claims = id_token
        .claims(&id_token_verifier, |_: Option<&Nonce>| Ok(()))
        .map_err(|e| {
            OidcError::UserinfoFailed(format!("Failed to extract ID token claims: {:?}", e))
        })?;
    let sub = claims.subject().as_str().to_string();
    let email = claims.email().map(|e| e.as_str().to_string());
    let name = claims
        .name()
        .and_then(|n| n.get(None))
        .map(|n| n.as_str().to_string());
    let preferred_username = claims.preferred_username().map(|u| u.as_str().to_string());

    Ok(UserInfo {
        sub,
        email,
        name,
        preferred_username,
    })
}

/// Generate authorization URL for OIDC login
pub async fn get_authorization_url(
    config: &AuthOidcConfig,
    redirect_uri: &str,
    state: String,
    nonce: String,
) -> Result<String, OidcError> {
    let issuer_url = IssuerUrl::new(config.issuer_url.clone())
        .map_err(|e| OidcError::InvalidIssuerUrl(e.to_string()))?;

    let http_client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| OidcError::DiscoveryFailed(format!("Failed to create HTTP client: {}", e)))?;

    let provider_metadata = CoreProviderMetadata::discover_async(issuer_url, &http_client)
        .await
        .map_err(|e| OidcError::DiscoveryFailed(format!("{:?}", e)))?;

    let client = CoreClient::from_provider_metadata(
        provider_metadata,
        ClientId::new(config.client_id.clone()),
        Some(ClientSecret::new(config.client_secret.clone())),
    );

    let redirect_url = RedirectUrl::new(redirect_uri.to_string())
        .map_err(|e| OidcError::InvalidIssuerUrl(e.to_string()))?;
    let (auth_url, _, _) = client
        .authorize_url(
            AuthenticationFlow::<CoreResponseType>::AuthorizationCode,
            || CsrfToken::new(state),
            || Nonce::new(nonce),
        )
        .set_redirect_uri(std::borrow::Cow::Owned(redirect_url))
        .add_scope(Scope::new("openid".to_string()))
        .add_scope(Scope::new("email".to_string()))
        .url();

    Ok(auth_url.to_string())
}
