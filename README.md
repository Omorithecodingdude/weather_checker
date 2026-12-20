# Weather Checker

Aplikasi CLI sederhana berbasis Rust untuk mengecek kondisi cuaca terkini berdasarkan nama kota menggunakan API publik [Open-Meteo](https://open-meteo.com/) (tanpa API key).

## Fitur

- Mencari koordinat kota (latitude & longitude) melalui Open-Meteo Geocoding API.
- Menampilkan informasi cuaca terkini:
  - Nama lokasi & negara
  - Koordinat
  - Kondisi cuaca (dalam bahasa Indonesia)
  - Suhu (°C)
  - Kecepatan angin (km/jam)

## Prasyarat

- [Rust & Cargo](https://www.rust-lang.org/tools/install) (mendukung Rust edition `2024`)

## Cara Menggunakan

Jalankan langsung dengan `cargo run`:

```bash
cargo run -- <nama_kota>
```

Contoh:

```bash
cargo run -- Banjarmasin
```

Atau build terlebih dahulu lalu jalankan binary-nya:

```bash
cargo build --release
./target/release/weather_checker Banjarmasin
```

## Dependensi

- `reqwest` — HTTP client untuk mengambil data dari API
- `serde` — Deserialisasi respons JSON
- `tokio` — Async runtime
