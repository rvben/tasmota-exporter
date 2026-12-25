use reqwest;
use serde_json;

#[tokio::main]
async fn main() {
    let url = "http://198.51.100.19/cm?cmnd=Status%2010";
    let response = reqwest::get(url).await.unwrap();
    let text = response.text().await.unwrap();
    
    println!("Raw response:\n{}", text);
    
    // Try to parse it
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    println!("\nParsed JSON:\n{}", serde_json::to_string_pretty(&parsed).unwrap());
    
    // Try to parse as our struct
    use tasmota_exporter::tasmota::SensorResponse;
    match serde_json::from_str::<SensorResponse>(&text) {
        Ok(sensors) => {
            println!("\nParsed as SensorResponse successfully!");
            if let Some(energy) = &sensors.status_sns.energy {
                println!("Energy data found:");
                println!("  Total: {} kWh", energy.total);
                println!("  Power: {} W", energy.power);
                println!("  Voltage: {} V", energy.voltage);
            } else {
                println!("No energy data found in response");
            }
        }
        Err(e) => {
            println!("\nFailed to parse as SensorResponse: {}", e);
        }
    }
}