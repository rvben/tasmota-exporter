use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct StatusResponse {
    pub status: Status,
    #[serde(rename = "StatusSTS")]
    pub status_sts: Option<StatusSts>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Status {
    pub module: u32,
    pub device_name: String,
    pub friendly_name: Vec<String>,
    pub topic: String,
    pub button_topic: String,
    pub power: String,
    pub power_on_state: u32,
    pub led_state: u32,
    pub led_mask: String,
    pub save_data: u32,
    pub save_state: u32,
    pub switch_topic: String,
    pub switch_mode: Vec<u32>,
    pub button_retain: u32,
    pub switch_retain: u32,
    pub sensor_retain: u32,
    pub power_retain: u32,
    pub info_retain: u32,
    pub state_retain: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct StatusSts {
    pub time: String,
    pub uptime: String,
    pub uptime_sec: u32,
    pub heap: u32,
    pub sleep_mode: String,
    pub sleep: u32,
    pub load_avg: u32,
    pub mqtt_count: u32,
    #[serde(rename = "POWER")]
    pub power: Option<String>,
    #[serde(rename = "POWER1")]
    pub power1: Option<String>,
    #[serde(rename = "POWER2")]
    pub power2: Option<String>,
    #[serde(rename = "POWER3")]
    pub power3: Option<String>,
    #[serde(rename = "POWER4")]
    pub power4: Option<String>,
    pub wifi: WifiStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct WifiStatus {
    #[serde(rename = "AP")]
    pub ap: u32,
    #[serde(rename = "SSId")]
    pub ssid: String,
    #[serde(rename = "BSSId")]
    pub bssid: String,
    pub channel: u32,
    pub mode: String,
    #[serde(rename = "RSSI")]
    pub rssi: u32,
    pub signal: i32,
    pub link_count: u32,
    pub downtime: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorResponse {
    #[serde(rename = "StatusSNS")]
    pub status_sns: StatusSns,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct StatusSns {
    pub time: String,
    #[serde(rename = "ENERGY", default)]
    pub energy: Option<Energy>,
    #[serde(rename = "AM2301", default)]
    pub am2301: Option<EnvironmentSensor>,
    #[serde(rename = "DHT11", default)]
    pub dht11: Option<EnvironmentSensor>,
    #[serde(rename = "DHT22", default)]
    pub dht22: Option<EnvironmentSensor>,
    #[serde(rename = "DS18B20", default)]
    pub ds18b20: Option<TemperatureSensor>,
    #[serde(rename = "BMP280", default)]
    pub bmp280: Option<PressureSensor>,
    #[serde(rename = "BME280", default)]
    pub bme280: Option<PressureSensor>,
    #[serde(rename = "BME680", default)]
    pub bme680: Option<PressureSensor>,
    pub temp_unit: Option<String>,
    pub pressure_unit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Energy {
    #[serde(default)]
    pub total_start_time: String,
    #[serde(default)]
    pub total: f64,
    #[serde(default)]
    pub yesterday: f64,
    #[serde(default)]
    pub today: f64,
    #[serde(default)]
    pub power: f64,
    #[serde(default)]
    pub apparent_power: f64,
    #[serde(default)]
    pub reactive_power: f64,
    #[serde(default)]
    pub factor: f64,
    #[serde(default)]
    pub voltage: f64,
    #[serde(default)]
    pub current: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct EnvironmentSensor {
    pub temperature: f64,
    pub humidity: f64,
    #[serde(rename = "DewPoint", default)]
    pub dew_point: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TemperatureSensor {
    #[serde(rename = "Id")]
    pub id: String,
    pub temperature: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PressureSensor {
    pub temperature: f64,
    pub humidity: Option<f64>,
    pub pressure: f64,
    #[serde(rename = "DewPoint", default)]
    pub dew_point: Option<f64>,
    pub sea_level_pressure: Option<f64>,
}

pub struct TasmotaClient {
    client: Client,
    base_url: String,
}

impl TasmotaClient {
    pub fn new(host: &str, timeout: Duration) -> Result<Self> {
        let client = Client::builder()
            .timeout(timeout)
            .build()?;
        
        let base_url = if host.starts_with("http://") || host.starts_with("https://") {
            host.to_string()
        } else {
            format!("http://{}", host)
        };

        Ok(Self { client, base_url })
    }

    pub async fn get_status(&self) -> Result<StatusResponse> {
        let url = format!("{}/cm?cmnd=Status%200", self.base_url);
        let response = self.client.get(&url).send().await?;
        let status = response.json().await?;
        Ok(status)
    }

    pub async fn get_sensors(&self) -> Result<SensorResponse> {
        let url = format!("{}/cm?cmnd=Status%2010", self.base_url);
        let response = self.client.get(&url).send().await?;
        let text = response.text().await?;
        
        // Debug log
        log::debug!("Raw sensor response from {}: {}", self.base_url, text);
        
        // Try to parse
        match serde_json::from_str::<SensorResponse>(&text) {
            Ok(sensors) => Ok(sensors),
            Err(e) => {
                log::error!("Failed to parse sensor response: {}\nRaw JSON: {}", e, text);
                Err(anyhow::anyhow!("JSON parse error: {}", e))
            }
        }
    }
}