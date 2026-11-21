# trim

keep a low-end linux laptop smooth.

## build
```
cargo build -p trim-core
cargo build -p trimd
cd apps/trim-gui && cargo tauri dev
```

## install
see packaging/install.sh

## appimage
best effort; unreliable on arch. supported path is the release binary plus PKGBUILD.
