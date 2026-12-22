# Kapal Survivors

Game Bullet Heaven / Survivors-like bertema kapal laut. Pixel art 2D, dibuat dengan **Bevy 0.20** (Rust), target Android (landscape).

Kapal menembak sendiri. Kamu cuma menggeser joystick, kumpulkan mutiara, naik level, pilih upgrade. Kraken muncul di menit ke-4: kalahkan untuk menang. Di tengah jalan ada gelombang hiu yang mengepung (menit 1:40 dan 2:50), cari celahnya.

## Cara dapat APK (tanpa pasang apa-apa di PC)

1. Buat repo baru di GitHub, upload semua isi folder ini.
2. Buka tab **Actions** → workflow **Build APK** jalan otomatis (build pertama sekitar 20-30 menit, berikutnya lebih cepat).
3. Selesai → buka run-nya → bagian **Artifacts** → unduh `kapal-survivors-apk` → pasang `app-debug.apk` di HP.

## Kontrol

- Sentuh dan geser di mana saja: joystick muncul di situ dan diam di titik itu. Geser jari makin jauh = kapal makin cepat.
- Setelah memilih kartu level up, jari yang masih menempel langsung jadi joystick.
- Tembak otomatis.
- LARI: tombol di pojok kanan bawah (Shift di PC). Kapal melaju 1,7x selama 1 detik, jeda 4,5 detik. Kalau joystick diam, kapal melaju lurus ke depan.
- Level up: sentuh salah satu dari 3 kartu.
- PC (buat coba): WASD / panah, angka 1-3 untuk kartu, Spasi untuk main ulang.

## Isi game

- Senjata: Pedang (mengibas busur di depan kapal, lalu melepas ombak yang menembus musuh; level 4 ke atas ombak juga ke belakang), Meriam, Harpun, Jangkar (berputar), Pusaran, Petir (menyambar musuh acak). Pasif: Layar (cepat), Lambung (nyawa), Jaring (tarik mutiara). Maksimal level 6 (pasif 5).
- Musuh: Ubur-ubur, Hiu (menit 0:25), Kepiting zig-zag (menit 0:45), Kapal bajak laut (menit 1:10), boss Kraken (menit 4:00; persen nyawanya tampil di HUD).
- Layar bergetar sebentar saat kapalmu kena hit.
- Ranjau: ditebar di belakang kapal, meledak saat musuh lewat dan melukai area kecil.
- Musuh kadang menjatuhkan hati merah: ambil untuk memulihkan nyawa.
- Saat Kraken muncul, musuh biasa dikurangi dan semua tembakan memprioritaskan Kraken. Kraken tidak pernah hilang walau kamu berlayar jauh, dan nyawanya tampil sebagai bar di atas layar.
- Musuh saling menjauh, jadi tidak lagi menumpuk di satu titik.
- Jeda: tombol II di pojok kanan atas, atau Esc / tombol Back. Sentuh layar untuk lanjut.

## Suara

Efek suara dibuat dengan skrip: `python3 tools/make_sounds.py` (hasilnya di `assets/sfx/*.wav`, semuanya buatan sendiri). Fitur Cargo `sound` aktif secara default. Build tanpa suara: `cargo build --no-default-features`. Volume dan jeda tiap bunyi ada di fungsi `Snd::tune`.

## Mengubah game

| Mau ubah | Di mana |
|---|---|
| Waktu Kraken muncul, jumlah musuh maksimal | konstanta di atas `src/lib.rs` (`BOSS_TIME`, `MAX_ENEMIES`, `SWARMS`) |
| Kekuatan musuh | fungsi `spawn_enemy` |
| Seberapa ramai musuh | `spawn_enemies` (jeda muncul, jumlah per muncul) dan `MAX_ENEMIES` |
| Hati (nyawa) | `HEART_CHANCE`, `HEART_HEAL` |
| Kenyamanan joystick | `JOY_R`, `JOY_DEAD`, `JOY_FULL` |
| Boost lari | `BOOST_TIME`, `BOOST_CD`, `BOOST_MULT` |
| Pedang | fungsi `sword` (jeda, jangkauan, damage, jumlah ombak) |
| Seberapa renggang musuh saling menjauh | `SEPARATION` (makin besar makin renggang, game makin sulit) |
| Senjata dan upgrade | fungsi `weapons`, `anchors`, enum `Upgrade` |
| Gambar | timpa file PNG di `assets/sprites/` (atau ubah `tools/make_sprites.py` lalu jalankan `python3 tools/make_sprites.py`) |

## Coba di PC

```
cargo run
cargo test --lib     # tes tanpa layar: main, naik level, mati, menang lawan Kraken

# simulasi keseimbangan: bot main otomatis, hasilnya menang/kalah dan level rata-rata
SIM_N=12 cargo test --lib sim_balans -- --ignored --nocapture
```

Setelah mengubah angka musuh atau senjata, jalankan simulasi itu. Patokan sekarang: bot pintar menang sekitar 80%, bot yang memilih upgrade acak sekitar 55%.

Butuh Rust terbaru (Bevy 0.20 minta 1.97.1 atau lebih baru).

## Belum ada (ide berikutnya)

Suara, menu utama, simpan skor, daftar senjata di HUD, panah arah Kraken, bajak laut yang menembak, ukuran UI mengikuti kerapatan layar, animasi gerak musuh.

Catatan: tombol Back Android belum diuji di HP sungguhan (tombol II di layar pasti jalan). `src/lib.rs.bak` = versi v4 sebelum perubahan ini.

## Baru di v9

- Grafik: garis tepi dan cahaya pada sprite, air baru, layar kapal, jejak buih (tools/enhance.py, jalankan sekali setelah make_sprites.py).

## Baru di v8

- Senjata: Meteor, Nova Api, Badai Es.
- Suasana laut berganti tiap 50 detik (siang, senja, malam, badai).
- Lebih mudah: damage musuh -35%, naik level lebih cepat, hati lebih sering, Kraken lebih lemah dan muncul di 3:30.
