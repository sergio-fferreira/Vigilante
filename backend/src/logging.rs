use grafana_plugin_sdk::backend;
use std::io::Write;
use tracing::info;
use tracing_subscriber::{EnvFilter, prelude::*};

pub fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter)
        .with(backend::layer())
        .init();
}

// Custom Writer that uses info!'s to log messages
pub struct TracingWriter;

impl Write for TracingWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let output = String::from_utf8_lossy(buf);

        info!("{}", output);

        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
