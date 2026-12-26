# qurany for Dart and Flutter

The Dart side of [qurany-core](https://github.com/bayramkotan/qurany-core). It talks to the native library through `dart:ffi` and has no dependencies.

```yaml
dependencies:
  qurany:
    git:
      url: https://github.com/bayramkotan/qurany-core
      path: dart
```

```dart
final q = Qurany.open(null, folder);          // folder: where bookmarks, notes and plans are kept; may be left out
q.run('ayah.show', {'ref': '2:255', 'meal': 'tr'});
await q.fetch('reading.get', {'id': 'warsh'});
q.run('reading.show', {'ref': '1', 'reading': 'warsh'});
```

The native library is in the archives of each [release](https://github.com/bayramkotan/qurany-core/releases): `lib/` in those for Linux, Windows and macOS. For Android, unpack `qurany_vX.Y.Z_android.tar.gz` into `android/app/src/main/`; it holds `jniLibs`. For iOS build it on a Mac and link it into the app:

```
cargo rustc --release --lib --crate-type staticlib --target aarch64-apple-ios
```
