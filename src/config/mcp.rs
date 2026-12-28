use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Mcp {
    #[env("MCP_ACCESS_TOKEN")]
    pub access_token: Option<String>,
    #[env("MCP_ALLOWED_ORIGINS")]
    pub allowed_origins: Option<String>,
}
