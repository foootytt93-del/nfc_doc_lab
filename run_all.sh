#!/data/data/com.termux/files/usr/bin/bash
set -euo pipefail

cd ~/nfc_doc_lab/core_rs
cargo test --lib
cargo run --bin demo

if [ -d ~/nfc_doc_lab/android_stub ] && command -v kotlinc >/dev/null 2>&1; then
  cd ~/nfc_doc_lab/android_stub
  kotlinc NfcReaderLab.kt -include-runtime -d NfcReaderLab.jar
  java -jar NfcReaderLab.jar
fi

mkdir -p ~/storage/downloads 2>/dev/null || true
tar -czf ~/nfc_doc_lab_backup.tar.gz -C ~ nfc_doc_lab
echo "OK: tests, demo, backup -> ~/nfc_doc_lab_backup.tar.gz"
