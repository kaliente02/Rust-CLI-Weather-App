use clap::Parser;
use reqwest;
use serde::Deserialize;

/// CLI Weather App
#[derive(Parser)]
#[command(author = "You", version, about = "Get current weather via API", long_about = None)]
struct Args {
    /// City name (e.g., "London")
    city: String,
}


/// Struct to parse API response
#[derive(Debug, Deserialize)]
struct WeatherResponse {
    main: Main,
    weather: Vec<Weather>,
}

#[derive(Debug, Deserialize)]
struct Main {
    temp: f64,
    humidity: u8,
}

#[derive(Debug, Deserialize)]
struct Weather {
    description: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let api_key = "YOUR_API_KEY"; // replace with your OpenWeatherMap API key
    let url = format!(
        "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=metric",
        args.city, api_key
    );

    let resp = reqwest::get(&url).await?.json::<WeatherResponse>().await?;

    println!("🌍 City: {}", args.city);
    println!("🌡️  Temp: {}°C", resp.main.temp);
    println!("💧 Humidity: {}%", resp.main.humidity);
    println!("☁️  Condition: {}", resp.weather[0].description);

    Ok(())
}

