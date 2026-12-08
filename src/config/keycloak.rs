use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Keycloak {
    #[env("KEYCLOAK_ENABLED", default = false)]
    pub enabled: bool,
    #[env("KEYCLOAK_ISSUER", default = "")]
    pub issuer: String,
    #[env("KEYCLOAK_CLIENT_ID", default = "")]
    pub client_id: String,
    #[env("KEYCLOAK_CLIENT_SECRET", default = "")]
    pub client_secret: String,
    #[env("KEYCLOAK_ADMIN_GROUP", default = "")]
    pub admin_group: String,
    #[env("KEYCLOAK_VIEWER_GROUP", default = "")]
    pub viewer_group: String,
}
