# KozMO Android

Oyunun kendisi `dominion-game` kütüphanesi. `crates/kozmo-android` onu `libkozmo.so`
olarak derliyor; bu Gradle projesi de kütüphaneyi bir `GameActivity` ile APK'ya
paketliyor. İlk hedef yatay tablet (arm64, Android 12+).

## Gerekenler

- rustup ile kurulmuş Rust ve Android hedefi: `rustup target add aarch64-linux-android`
  (emülatörde denemek için `x86_64-linux-android` de).
- `cargo install cargo-ndk`
- Android SDK: `platforms;android-34`, `build-tools;34.0.0` ve bir NDK. `ANDROID_HOME`
  (ve `ANDROID_NDK_HOME`) tanımlı olmalı.
- JDK 17. Gradle 8.6 daha yeni JDK'larda çalışmıyor.

## Derleme

Depo kökünden:

```sh
cargo ndk -t arm64-v8a -P 31 -o android/app/src/main/jniLibs build --profile mobile -p kozmo-android
cd android && ./gradlew assembleRelease
```

- `-P 31` uygulamanın en düşük Android sürümü (minSdk). `aaudio` ses kütüphanesi ancak bununla bağlanıyor.
- `--profile mobile` (kök `Cargo.toml`): tam LTO, sembolsüz. Hızlı deneme derlemesi için `--release` yeterli.
- Sürüm numarası kök `Cargo.toml`'dan geliyor: `0.5.1` → `versionName 0.5.1`, `versionCode 501`.

## Emülatörde deneme

```sh
cargo ndk -t x86_64 -P 31 -o android/app/src/main/jniLibs build --release -p kozmo-android
cd android && ./gradlew -Pabis=arm64-v8a,x86_64 assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Emülatörü `-gpu host` ile başlat. Yazılımla çizimde (SwiftShader) oyun saniyede birkaç
kare çizer, dokunuşlar kaçar.

## İmzalama

`assembleRelease` imzayı ortam değişkenlerinden alır: `KOZMO_KEYSTORE` (dosya yolu),
`KOZMO_KEYSTORE_PASSWORD`, `KOZMO_KEY_ALIAS`, `KOZMO_KEY_PASSWORD`. Bunlar yoksa APK
imzasız çıkar ve kurulamaz. CI'da aynı bilgiler depo sırlarından gelir (`KOZMO_KEYSTORE_BASE64`
ve diğerleri). Sırlar yoksa APK yalnız iş çıktısı olarak yüklenir, sürüme eklenmez.
Anahtar deposu (keystore) depoya girmez: kaybolursa yüklü uygulamalar güncellenemez.

## Lisans

KozMO GPL-3.0-or-later. Her APK `assets/licenses/` altında `LICENSE` (bildirim), `COPYING` (GPL-3.0 tam metni) ve
`ASSET_LICENSES.md` taşır (Gradle `copyLicenses` görevi).

## Dokunmatik kontroller

| Hareket | Etkisi |
|---|---|
| Haritada tek parmak | Kaydırma |
| İki parmak | Kıstırarak yakınlaştırma, kaydırma |
| Kısa dokunuş | Evren ya da geçit seçme (seçili evrene tekrar dokununca ortalanır) |
| Panelde parmak sürükleme | Paneli kaydırma |

Her klavye kısayolunun ekranda bir düğmesi de var. Oyun, Android onu arka plana
aldığında otomatik kaydı yazıyor; kayıtlar uygulamanın özel depolama alanında duruyor.
