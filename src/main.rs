use serde::Deserialize;
use std::env;
use std::error::Error;

// Struct untuk menampung hasil pencarian koordinat kota (Geocoding API)
#[derive(Deserialize)]
struct GeoResponse {
    results: Option<Vec<Location>>,
}

#[derive(Deserialize)]
struct Location {
    name: String,
    country: Option<String>,
    latitude: f64,
    longitude: f64,
}

// Struct untuk menampung data cuaca (Weather API)
#[derive(Deserialize)]
struct WeatherResponse {
    current_weather: CurrentWeather,
}

#[derive(Deserialize)]
struct CurrentWeather {
    temperature: f64,
    windspeed: f64,
    weathercode: u8,
}

// Mengubah kode cuaca WMO menjadi deskripsi bahasa Indonesia
fn deskripsi_cuaca(code: u8) -> &'static str {
    match code {
        0 => "Cerah",
        1 | 2 | 3 => "Cerah Berawan",
        45 | 48 => "Berkabut",
        51 | 53 | 55 => "Gerimis Ringan hingga Sedang",
        61 | 63 | 65 => "Hujan",
        71 | 73 | 75 => "Hujan Salju",
        80..=82 => "Hujan Lebat",
        95 | 96 | 99 => "Badai Petir",
        _ => "Kondisi Tidak Diketahui",
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // 1. Mengambil argumen nama kota dari terminal
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Cara penggunaan: cargo run -- <nama_kota>");
        eprintln!("Contoh: cargo run -- Banjarmasin");
        return Ok(());
    }

    let nama_kota = args[1..].join(" ");
    let client = reqwest::Client::new();

    println!("Mencari data cuaca untuk '{}'...", nama_kota);

    // 2. Mengambil koordinat (latitude & longitude) berdasarkan nama kota
    let geo_url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=id&format=json",
        nama_kota
    );

    let geo_res: GeoResponse = client.get(&geo_url).send().await?.json().await?;

    // Mengecek apakah kota ditemukan
    let lokasi = match geo_res.results.and_then(|mut r| r.pop()) {
        Some(loc) => loc,
        None => {
            println!("Kota '{}' tidak ditemukan.", nama_kota);
            return Ok(());
        }
    };

    // 3. Mengambil data cuaca terkini berdasarkan koordinat yang didapat
    let weather_url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true",
        lokasi.latitude, lokasi.longitude
    );

    let weather_res: WeatherResponse = client.get(&weather_url).send().await?.json().await?;
    let cuaca = weather_res.current_weather;

    // 4. Menampilkan hasil ke terminal
    let negara = lokasi.country.unwrap_or_else(|| "Tidak diketahui".to_string());
    
    println!("\n==================================");
    println!("Lokasi     : {}, {}", lokasi.name, negara);
    println!("Koordinat  : {:.2}, {:.2}", lokasi.latitude, lokasi.longitude);
    println!("Kondisi    : {}", deskripsi_cuaca(cuaca.weathercode));
    println!("Suhu       : {}°C", cuaca.temperature);
    println!("Angin      : {} km/jam", cuaca.windspeed);
    println!("==================================");

    Ok(())
}