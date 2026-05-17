# YewChat 💬

> Source code for [Let’s Build a Websocket Chat Project With Rust and Yew 0.19 🦀](https://fsjohnny.medium.com/lets-build-a-websockets-project-with-rust-and-yew-0-19-60720367399f)

## Install

1. Install the required toolchain dependencies:
   ```npm i```

2. Follow the YewChat post!

## Branches

This repository is divided to branches that correspond to the blog post sections:

* main - The starter code.
* routing - The code at the end of the Routing section.
* components-part1 - The code at the end of the Components-Phase 1 section.
* websockets - The code at the end of the Hello Websockets! section.
* components-part2 - The code at the end of the Components-Phase 2 section.
* websockets-part2 - The code at the end of the WebSockets-Phase 2 section.


# WebChat Client - Rust Yew & WebAssembly (Tutorial 3)

Repository ini berisi antarmuka *frontend* untuk aplikasi WebChat. Aplikasi ini ditulis menggunakan bahasa Rust dengan framework Yew (v0.19) dan dikompilasi menjadi WebAssembly (WASM) agar dapat dijalankan langsung di dalam *browser*.

## 🛠️ Teknologi yang Digunakan
- **Rust & WebAssembly (WASM)**: Bahasa pemrograman utama dan target kompilasi untuk performa tinggi di *browser*.
- **Yew Framework (v0.19)**: Framework berbasis komponen untuk pengembangan UI di ekosistem Rust.
- **yew-router & yew-agent**: Digunakan untuk navigasi halaman dan sistem *Event Bus* (komunikasi data asinkron antar komponen).
- **Trunk**: *Build tool* dan *development server* khusus untuk ekosistem WebAssembly Rust (menggantikan Webpack).
- **Tailwind CSS**: Framework CSS (melalui skrip CDN) untuk tata letak dan penataan gaya antarmuka.

## 📁 Struktur Direktori Utama
- `src/components/`: Berisi komponen antarmuka Yew (`login.rs`, `chat.rs`).
- `src/services/`: Berisi logika koneksi jaringan (`websocket.rs`) dan *dispatcher* pesan (`event_bus.rs`).
- `src/lib.rs`: Titik masuk (*entry point*) aplikasi dan konfigurasi *routing* global.
- `index.html`: Berkas HTML utama tempat Trunk menyuntikkan *bundle* WASM.

## 🚀 Cara Menjalankan (Panduan Asdos)

Aplikasi ini dikonfigurasi untuk menggunakan **Trunk** sebagai *build tool* utama untuk menghindari isu kompatibilitas proses *parsing* modul WebAssembly versi terbaru pada Webpack 5 bawaan.

**Prasyarat Penting:** Pastikan Server WebSocket (Node.js) di repositori sebelah sudah berjalan di *port* `8080` terlebih dahulu.

1. Pastikan `trunk` sudah terinstal di komputer Anda. Jika belum, instal secara global melalui Cargo:
   ```bash
   cargo install trunk
   ```
   *(Catatan: Alternatifnya, Anda dapat menggunakan binary `trunk.exe` mandiri yang diletakkan langsung di dalam root folder proyek ini).*
2. Buka terminal dan arahkan ke direktori repositori ini (`tutorial-3-client`).
3. Jalankan *development server* menggunakan Trunk dengan perintah:
   ```bash
   trunk serve --port 8000 --open
   ```
4. Perintah di atas akan secara otomatis mem-*build* proyek, menyuntikkan WASM ke `index.html`, dan membuka peramban secara otomatis di alamat **`http://localhost:8000`**.
5. Silakan buka dua *tab* *browser* yang berbeda pada alamat tersebut, masukkan *username* yang berbeda pada halaman login, dan uji coba fitur percakapan *real-time*.