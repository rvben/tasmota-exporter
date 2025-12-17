use crate::tasmota::{Energy, EnvironmentSensor, PressureSensor, SensorResponse, StatusResponse, TemperatureSensor};
use once_cell::sync::Lazy;
use prometheus::{GaugeVec, IntGaugeVec, Opts, register_gauge_vec, register_int_gauge_vec};

// Device status metrics
static DEVICE_INFO: Lazy<IntGaugeVec> = Lazy::new(|| {
    register_int_gauge_vec!(
        Opts::new("tasmota_device_info", "Tasmota device information"),
        &["device", "name", "topic", "module"]
    ).expect("Failed to create device_info metric")
});

static POWER_STATE: Lazy<IntGaugeVec> = Lazy::new(|| {
    register_int_gauge_vec!(
        Opts::new("tasmota_power_state", "Power state (0=off, 1=on)"),
        &["device", "name", "channel"]
    ).expect("Failed to create power_state metric")
});

static LED_STATE: Lazy<IntGaugeVec> = Lazy::new(|| {
    register_int_gauge_vec!(
        Opts::new("tasmota_led_state", "LED state"),
        &["device", "name"]
    ).expect("Failed to create led_state metric")
});

static WIFI_RSSI: Lazy<IntGaugeVec> = Lazy::new(|| {
    register_int_gauge_vec!(
        Opts::new("tasmota_wifi_rssi", "WiFi RSSI percentage"),
        &["device", "name"]
    ).expect("Failed to create wifi_rssi metric")
});

static WIFI_SIGNAL: Lazy<IntGaugeVec> = Lazy::new(|| {
    register_int_gauge_vec!(
        Opts::new("tasmota_wifi_signal_dbm", "WiFi signal strength in dBm"),
        &["device", "name"]
    ).expect("Failed to create wifi_signal metric")
});

static UPTIME_SECONDS: Lazy<IntGaugeVec> = Lazy::new(|| {
    register_int_gauge_vec!(
        Opts::new("tasmota_uptime_seconds", "Device uptime in seconds"),
        &["device", "name"]
    ).expect("Failed to create uptime_seconds metric")
});

static HEAP_MEMORY: Lazy<IntGaugeVec> = Lazy::new(|| {
    register_int_gauge_vec!(
        Opts::new("tasmota_heap_kb", "Available heap memory in KB"),
        &["device", "name"]
    ).expect("Failed to create heap_memory metric")
});

// Energy metrics
static ENERGY_TOTAL: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_energy_total_kwh", "Total energy consumption in kWh"),
        &["device", "name"]
    ).expect("Failed to create energy_total metric")
});

static ENERGY_YESTERDAY: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_energy_yesterday_kwh", "Yesterday's energy consumption in kWh"),
        &["device", "name"]
    ).expect("Failed to create energy_yesterday metric")
});

static ENERGY_TODAY: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_energy_today_kwh", "Today's energy consumption in kWh"),
        &["device", "name"]
    ).expect("Failed to create energy_today metric")
});

static POWER: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_power_watts", "Current power consumption in watts"),
        &["device", "name"]
    ).expect("Failed to create power metric")
});

static APPARENT_POWER: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_apparent_power_va", "Apparent power in VA"),
        &["device", "name"]
    ).expect("Failed to create apparent_power metric")
});

static REACTIVE_POWER: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_reactive_power_var", "Reactive power in VAR"),
        &["device", "name"]
    ).expect("Failed to create reactive_power metric")
});

static POWER_FACTOR: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_power_factor", "Power factor"),
        &["device", "name"]
    ).expect("Failed to create power_factor metric")
});

static VOLTAGE: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_voltage_volts", "Voltage in volts"),
        &["device", "name"]
    ).expect("Failed to create voltage metric")
});

static CURRENT: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_current_amperes", "Current in amperes"),
        &["device", "name"]
    ).expect("Failed to create current metric")
});

// Environment metrics
static TEMPERATURE: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_temperature_celsius", "Temperature in celsius"),
        &["device", "name", "sensor"]
    ).expect("Failed to create temperature metric")
});

static HUMIDITY: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_humidity_percent", "Relative humidity in percent"),
        &["device", "name", "sensor"]
    ).expect("Failed to create humidity metric")
});

static DEW_POINT: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_dew_point_celsius", "Dew point in celsius"),
        &["device", "name", "sensor"]
    ).expect("Failed to create dew_point metric")
});

static PRESSURE: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_pressure_hpa", "Atmospheric pressure in hPa"),
        &["device", "name", "sensor"]
    ).expect("Failed to create pressure metric")
});

static SEA_LEVEL_PRESSURE: Lazy<GaugeVec> = Lazy::new(|| {
    register_gauge_vec!(
        Opts::new("tasmota_sea_level_pressure_hpa", "Sea level pressure in hPa"),
        &["device", "name", "sensor"]
    ).expect("Failed to create sea_level_pressure metric")
});

pub struct Metrics;

impl Metrics {
    pub fn new() -> Self {
        // Force initialization of all metrics by accessing them
        // This ensures they're registered before we start using them
        log::info!("Initializing metrics...");
        let _ = &*DEVICE_INFO;
        let _ = &*POWER_STATE;
        let _ = &*LED_STATE;
        let _ = &*WIFI_RSSI;
        let _ = &*WIFI_SIGNAL;
        let _ = &*UPTIME_SECONDS;
        let _ = &*HEAP_MEMORY;
        let _ = &*ENERGY_TOTAL;
        let _ = &*ENERGY_YESTERDAY;
        let _ = &*ENERGY_TODAY;
        let _ = &*POWER;
        let _ = &*APPARENT_POWER;
        let _ = &*REACTIVE_POWER;
        let _ = &*POWER_FACTOR;
        let _ = &*VOLTAGE;
        let _ = &*CURRENT;
        let _ = &*TEMPERATURE;
        let _ = &*HUMIDITY;
        let _ = &*DEW_POINT;
        let _ = &*PRESSURE;
        let _ = &*SEA_LEVEL_PRESSURE;
        log::info!("Metrics initialized successfully");
        Self
    }

    pub fn update_device_status(&self, device: &str, status: &StatusResponse) {
        let name = &status.status.device_name;
        let module = status.status.module.to_string();

        DEVICE_INFO
            .with_label_values(&[device, name, &status.status.topic, &module])
            .set(1);

        LED_STATE
            .with_label_values(&[device, name])
            .set(status.status.led_state as i64);

        // Update power state from StatusSTS if available
        if let Some(status_sts) = &status.status_sts {
            // Check for single power state
            if let Some(power) = &status_sts.power {
                let value = if power == "ON" { 1 } else { 0 };
                POWER_STATE
                    .with_label_values(&[device, name, "0"])
                    .set(value);
            }
            // Check for multiple power states
            if let Some(power1) = &status_sts.power1 {
                let value = if power1 == "ON" { 1 } else { 0 };
                POWER_STATE
                    .with_label_values(&[device, name, "1"])
                    .set(value);
            }
            if let Some(power2) = &status_sts.power2 {
                let value = if power2 == "ON" { 1 } else { 0 };
                POWER_STATE
                    .with_label_values(&[device, name, "2"])
                    .set(value);
            }
            if let Some(power3) = &status_sts.power3 {
                let value = if power3 == "ON" { 1 } else { 0 };
                POWER_STATE
                    .with_label_values(&[device, name, "3"])
                    .set(value);
            }
            if let Some(power4) = &status_sts.power4 {
                let value = if power4 == "ON" { 1 } else { 0 };
                POWER_STATE
                    .with_label_values(&[device, name, "4"])
                    .set(value);
            }

            // Update WiFi and system metrics
            WIFI_RSSI
                .with_label_values(&[device, name])
                .set(status_sts.wifi.rssi as i64);
            WIFI_SIGNAL
                .with_label_values(&[device, name])
                .set(status_sts.wifi.signal as i64);
            UPTIME_SECONDS
                .with_label_values(&[device, name])
                .set(status_sts.uptime_sec as i64);
            HEAP_MEMORY
                .with_label_values(&[device, name])
                .set(status_sts.heap as i64);
        }
    }

    pub fn update_sensors(&self, device: &str, name: &str, sensors: &SensorResponse) {
        let sns = &sensors.status_sns;

        // Update energy metrics
        if let Some(energy) = &sns.energy {
            log::debug!("Updating energy metrics for {} ({}): Power={}W, Voltage={}V", name, device, energy.power, energy.voltage);
            self.update_energy_metrics(device, name, energy);
        } else {
            log::debug!("No energy data for {} ({})", name, device);
        }

        // Update environment sensors
        if let Some(sensor) = &sns.am2301 {
            self.update_environment_sensor(device, name, "AM2301", sensor);
        }
        if let Some(sensor) = &sns.dht11 {
            self.update_environment_sensor(device, name, "DHT11", sensor);
        }
        if let Some(sensor) = &sns.dht22 {
            self.update_environment_sensor(device, name, "DHT22", sensor);
        }
        if let Some(sensor) = &sns.ds18b20 {
            self.update_temperature_sensor(device, name, "DS18B20", sensor);
        }
        if let Some(sensor) = &sns.bmp280 {
            self.update_pressure_sensor(device, name, "BMP280", sensor);
        }
        if let Some(sensor) = &sns.bme280 {
            self.update_pressure_sensor(device, name, "BME280", sensor);
        }
        if let Some(sensor) = &sns.bme680 {
            self.update_pressure_sensor(device, name, "BME680", sensor);
        }
    }

    fn update_energy_metrics(&self, device: &str, name: &str, energy: &Energy) {
        ENERGY_TOTAL
            .with_label_values(&[device, name])
            .set(energy.total);
        ENERGY_YESTERDAY
            .with_label_values(&[device, name])
            .set(energy.yesterday);
        ENERGY_TODAY
            .with_label_values(&[device, name])
            .set(energy.today);
        POWER
            .with_label_values(&[device, name])
            .set(energy.power);
        APPARENT_POWER
            .with_label_values(&[device, name])
            .set(energy.apparent_power);
        REACTIVE_POWER
            .with_label_values(&[device, name])
            .set(energy.reactive_power);
        POWER_FACTOR
            .with_label_values(&[device, name])
            .set(energy.factor);
        VOLTAGE
            .with_label_values(&[device, name])
            .set(energy.voltage);
        CURRENT
            .with_label_values(&[device, name])
            .set(energy.current);
    }

    fn update_environment_sensor(&self, device: &str, name: &str, sensor_type: &str, sensor: &EnvironmentSensor) {
        TEMPERATURE
            .with_label_values(&[device, name, sensor_type])
            .set(sensor.temperature);
        HUMIDITY
            .with_label_values(&[device, name, sensor_type])
            .set(sensor.humidity);
        if let Some(dew_point) = sensor.dew_point {
            DEW_POINT
                .with_label_values(&[device, name, sensor_type])
                .set(dew_point);
        }
    }

    fn update_temperature_sensor(&self, device: &str, name: &str, sensor_type: &str, sensor: &TemperatureSensor) {
        TEMPERATURE
            .with_label_values(&[device, name, sensor_type])
            .set(sensor.temperature);
    }

    fn update_pressure_sensor(&self, device: &str, name: &str, sensor_type: &str, sensor: &PressureSensor) {
        TEMPERATURE
            .with_label_values(&[device, name, sensor_type])
            .set(sensor.temperature);
        if let Some(humidity) = sensor.humidity {
            HUMIDITY
                .with_label_values(&[device, name, sensor_type])
                .set(humidity);
        }
        PRESSURE
            .with_label_values(&[device, name, sensor_type])
            .set(sensor.pressure);
        if let Some(dew_point) = sensor.dew_point {
            DEW_POINT
                .with_label_values(&[device, name, sensor_type])
                .set(dew_point);
        }
        if let Some(sea_level) = sensor.sea_level_pressure {
            SEA_LEVEL_PRESSURE
                .with_label_values(&[device, name, sensor_type])
                .set(sea_level);
        }
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}
