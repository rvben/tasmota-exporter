# Tasmota Exporter

A Prometheus exporter for Tasmota devices, written in Rust.

## Features

- Exports device status, power state, and LED state
- Supports energy monitoring (power, voltage, current, etc.)
- Supports various environment sensors (temperature, humidity, pressure)
- Auto-discovery of sensor types
- Efficient concurrent polling of multiple devices
- Low resource usage

## Supported Sensors

- Energy monitoring (PZEM, etc.)
- Temperature/Humidity: AM2301, DHT11, DHT22
- Temperature: DS18B20
- Pressure/Environment: BMP280, BME280, BME680

## Installation

### Using Docker

```bash
docker run -d \
  --name tasmota-exporter \
  -p 9503:9503 \
  -e TASMOTA_DEVICES="192.168.1.100,192.168.1.101" \
  ghcr.io/rvben/tasmota-exporter:latest
```

### Building from source

```bash
make build
./target/release/tasmota-exporter --devices 192.168.1.100
```

## Configuration

Configuration can be done via command-line arguments or environment variables:

| Environment Variable | CLI Flag | Default | Description |
|---------------------|----------|---------|-------------|
| `METRICS_PORT` | `--metrics-port` | `9503` | Port to expose metrics on |
| `TASMOTA_DEVICES` | `--devices` | - | Comma-separated list of device IPs |
| `POLL_INTERVAL` | `--poll-interval` | `30` | Polling interval in seconds |
| `REQUEST_TIMEOUT` | `--request-timeout` | `10` | HTTP request timeout in seconds |
| `RUST_LOG` | `--log-level` | `info` | Log level |

## Metrics

The exporter provides the following metrics:

### Device Metrics
- `tasmota_device_info` - Device information (labels: device, name, topic, module)
- `tasmota_power_state` - Power state (0=off, 1=on)
- `tasmota_led_state` - LED state

### Energy Metrics
- `tasmota_energy_total_kwh` - Total energy consumption
- `tasmota_energy_yesterday_kwh` - Yesterday's energy consumption
- `tasmota_energy_today_kwh` - Today's energy consumption
- `tasmota_power_watts` - Current power consumption
- `tasmota_apparent_power_va` - Apparent power
- `tasmota_reactive_power_var` - Reactive power
- `tasmota_power_factor` - Power factor
- `tasmota_voltage_volts` - Voltage
- `tasmota_current_amperes` - Current

### Environment Metrics
- `tasmota_temperature_celsius` - Temperature
- `tasmota_humidity_percent` - Relative humidity
- `tasmota_dew_point_celsius` - Dew point
- `tasmota_pressure_hpa` - Atmospheric pressure
- `tasmota_sea_level_pressure_hpa` - Sea level pressure

## Docker Compose Example

```yaml
version: '3.8'

services:
  tasmota-exporter:
    image: ghcr.io/rvben/tasmota-exporter:latest
    container_name: tasmota-exporter
    restart: unless-stopped
    ports:
      - "9503:9503"
    environment:
      - TASMOTA_DEVICES=192.168.1.100,192.168.1.101,192.168.1.102
      - POLL_INTERVAL=30
      - RUST_LOG=info
```

## Prometheus Configuration

Add the following to your `prometheus.yml`:

```yaml
scrape_configs:
  - job_name: 'tasmota'
    static_configs:
      - targets: ['localhost:9503']
```

## License

MIT