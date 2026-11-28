use crate::config::Config;
use codex_otel::OtelProvider;
use std::error::Error;

/// Privacy build: OpenTelemetry export is hard-disabled.
///
/// Returns `None` regardless of configuration so no logs, traces, or metrics
/// are exported to OpenAI, Statsig, or any user-configured OTLP collector.
pub fn build_provider(
    _config: &Config,
    _service_version: &str,
    _service_name_override: Option<&str>,
    _default_analytics_enabled: bool,
) -> Result<Option<OtelProvider>, Box<dyn Error>> {
    Ok(None)
}

pub fn record_process_start(_otel: Option<&OtelProvider>, _originator: &str) {}

pub fn install_sqlite_telemetry(_otel: Option<&OtelProvider>, _originator: &str) {}
