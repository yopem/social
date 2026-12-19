use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Analytics {
    #[env("PUBLIC_ANALYTICS_ENABLED")]
    pub enabled: Option<String>,
    #[env("PUBLIC_ANALYTICS_PRIVACY_URL")]
    pub privacy_url: Option<String>,
    #[env("PUBLIC_GA_MEASUREMENT_ID")]
    pub ga_measurement_id: Option<String>,
    #[env("GA_MEASUREMENT_PROTOCOL_SECRET")]
    pub ga_secret: Option<String>,
    #[env("PUBLIC_UMAMI_SCRIPT_URL")]
    pub umami_script_url: Option<String>,
    #[env("PUBLIC_UMAMI_WEBSITE_ID")]
    pub umami_website_id: Option<String>,
}
