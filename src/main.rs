mod config;
mod tasmota;
mod metrics;

use actix_web::{middleware, web, App, HttpResponse, HttpServer};
use anyhow::Result;
use clap::Parser;
use log::{error, info, warn};
use prometheus::{Encoder, Registry, TextEncoder};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time;

use crate::config::Config;
use crate::metrics::Metrics;
use crate::tasmota::TasmotaClient;

#[derive(Clone)]
struct AppState {
    config: Arc<Config>,
    registry: Registry,
    metrics: Arc<Metrics>,
    devices: Arc<Mutex<HashMap<String, String>>>, // device -> name mapping
}

async fn metrics_handler(data: web::Data<AppState>) -> HttpResponse {
    let encoder = TextEncoder::new();
    let metric_families = data.registry.gather();
    let mut buffer = vec![];
    
    if let Err(e) = encoder.encode(&metric_families, &mut buffer) {
        error!("Failed to encode metrics: {}", e);
        return HttpResponse::InternalServerError().body("Failed to encode metrics");
    }
    
    HttpResponse::Ok()
        .content_type("text/plain; version=0.0.4")
        .body(buffer)
}

async fn health_handler(data: web::Data<AppState>) -> HttpResponse {
    let devices = data.devices.lock().unwrap();
    let total_devices = devices.len();
    
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "devices": total_devices,
    }))
}

async fn poll_device(host: String, state: AppState, timeout: Duration) {
    let client = match TasmotaClient::new(&host, timeout) {
        Ok(client) => client,
        Err(e) => {
            error!("Failed to create client for {}: {}", host, e);
            return;
        }
    };

    loop {
        // Get device status
        match client.get_status().await {
            Ok(status) => {
                let device_name = status.status.device_name.clone();
                
                // Store device mapping
                {
                    let mut devices = state.devices.lock().unwrap();
                    devices.insert(host.clone(), device_name.clone());
                }
                
                // Update status metrics
                state.metrics.update_device_status(&host, &status);
                
                // Get sensor data
                match client.get_sensors().await {
                    Ok(sensors) => {
                        state.metrics.update_sensors(&host, &device_name, &sensors);
                        info!("Updated metrics for {} ({})", device_name, host);
                    }
                    Err(e) => {
                        warn!("Failed to get sensors from {} ({}): {}", device_name, host, e);
                    }
                }
            }
            Err(e) => {
                error!("Failed to get status from {}: {}", host, e);
            }
        }
        
        time::sleep(state.config.poll_interval()).await;
    }
}

#[actix_web::main]
async fn main() -> Result<()> {
    let config = Config::parse();
    
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(&config.log_level))
        .init();
    
    info!("Starting Tasmota Exporter v{}", env!("CARGO_PKG_VERSION"));
    
    // Initialize metrics (uses default registry via lazy_static)
    let metrics = Arc::new(Metrics::new());

    // Use the default Prometheus registry for gathering metrics
    let registry = prometheus::default_registry().clone();
    
    let app_state = AppState {
        config: Arc::new(config.clone()),
        registry: registry.clone(),
        metrics: metrics.clone(),
        devices: Arc::new(Mutex::new(HashMap::new())),
    };
    
    // Start polling tasks for each device
    for device in config.devices.iter() {
        let host = device.clone();
        let state = app_state.clone();
        let timeout = config.request_timeout();
        
        info!("Starting poller for device: {}", host);
        tokio::spawn(async move {
            poll_device(host, state, timeout).await;
        });
    }
    
    if config.devices.is_empty() {
        warn!("No Tasmota devices configured. Set TASMOTA_DEVICES environment variable.");
    }
    
    // Start HTTP server
    info!("Starting metrics server on port {}", config.metrics_port);
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(middleware::Logger::default())
            .route("/metrics", web::get().to(metrics_handler))
            .route("/health", web::get().to(health_handler))
    })
    .bind(("0.0.0.0", config.metrics_port))?
    .run()
    .await?;
    
    Ok(())
}