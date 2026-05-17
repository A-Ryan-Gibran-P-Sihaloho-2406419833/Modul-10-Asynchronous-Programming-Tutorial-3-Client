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



# Eksperimen 3.2: Be Creative! - Kustomisasi Antarmuka & Fungsionalitas Klien

Bagian ini mendokumentasikan serangkaian kreativitas, perombakan visual, penambahan halaman baru, hingga perbaikan masalah tata letak (*layout bug fix*) yang telah diimplementasikan pada aplikasi WebChat berbasis Yew ini.

## 🛠️ Perubahan & Kreativitas yang Diimplementasikan

1. **Transformasi Tema Visual (Soft Dark Mode)**
   - Mengubah skema warna terang bawaan blog menjadi tema gelap yang elegan menggunakan utilitas kelas warna `bg-slate-900`, `bg-slate-800`, dan teks kontras `text-slate-200` dari Tailwind CSS.
   - Menambahkan aksen warna emas/kuning cerah (`bg-yellow-500` dan `text-yellow-400`) pada tombol aksi utama, indikator pengguna *online*, dan nama pengirim pesan agar antarmuka terlihat modern dan sangat nyaman di mata untuk penggunaan jangka panjang.

2. **Perbaikan Masalah Ruang Putih (Fix Layout White Space Bug)**
   - Memperbaiki isu di mana halaman luar peramban ikut ter-scroll dan menyisakan ruang putih kosong (*white space*) di bawah area input.
   - Perbaikan dilakukan dengan mengunci kontainer utama menggunakan kelas `h-full overflow-hidden` pada file `chat.rs`, serta menyematkan properti `shrink-0` pada bilah atas (*header*) dan wadah input agar dimensinya tetap konsisten dan tidak tertekan saat ruang obrolan mulai penuh.

3. **Fungsionalitas Pengiriman Pesan Menggunakan Tombol "Enter"**
   - Menambahkan kenyamanan pengalaman pengguna (*UX*) dengan mengimplementasikan penangkap aktivitas papan ketik (*keyboard event listener*) berupa `onkeypress` di dalam tag elemen input teks.
   - Logika program akan memeriksa secara asinkron; jika tombol yang ditekan terdeteksi sebagai `"Enter"`, sistem akan langsung memicu penyerahan pesan (`Msg::SubmitMessage`) tanpa pengguna harus mengeklik tombol pesawat dengan tetikus (*mouse*).

4. **Penambahan Halaman Baru (About Page & Custom Routing)**
   - Membuat komponen fungsional baru bernama `About` di dalam berkas `src/components/about.rs` yang berisi kalimat kreatif, ikon emoji 🦀, serta ajakan kontekstual untuk mengeksplorasi ekosistem Rust.
   - Memperluas cakupan navigasi global pada `src/lib.rs` dengan mendaftarkan varian rute baru `Route::About` pada jalur `/about` dan memperbarui fungsi `switch` untuk me-render halaman tersebut secara dinamis.

---

## 📸 Dokumentasi Visual Aplikasi

Berikut adalah bukti tangkapan layar (*screenshot*) dari hasil rombakan aplikasi WebChat setelah modifikasi kreatif:

### 1. Halaman Login Baru 
![Halaman Login Baru](img/img.png)

### 2. Halaman Tambahan "About" 
![Halaman About Baru](img/img_1.png)

### 3. Ruang Obrolan Interaktif 
![Ruang Obrolan Baru](img/img_2.png)