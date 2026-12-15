#!/usr/bin/env python3
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
WAJIB = [
    "README.md", "docs/VISI-DAN-PRINSIP.md", "docs/ARSITEKTUR.md",
    "docs/PHASE-1.md", "docs/KEPUTUSAN-ARSITEKTUR.md",
    "struktur/inti-sistem", "struktur/perangkat", "struktur/layanan-sistem",
    "struktur/desktop", "struktur/aplikasi-asli",
    "struktur/kompatibilitas/windows", "struktur/kompatibilitas/macos",
    "struktur/kompatibilitas/linux", "struktur/kompatibilitas/android",
    "struktur/perkakas-pengembangan", "struktur/pengujian",
]
hilang = [p for p in WAJIB if not (ROOT / p).exists()]
if hilang:
    print("GAGAL: bagian belum ada:", ", ".join(hilang))
    sys.exit(1)

visi = (ROOT / "docs/VISI-DAN-PRINSIP.md").read_text(encoding="utf-8").lower()
for istilah in ["sistem operasi mandiri", "bahasa indonesia", "kompatibilitas aplikasi", "sistem operasi tamu", ".nas"]:
    if istilah not in visi:
        print("GAGAL: prinsip belum tercatat:", istilah)
        sys.exit(1)

print("LULUS: seluruh bagian wajib Phase 1 tersedia.")
print("LULUS: prinsip OS mandiri, Bahasa Indonesia, format NAS, dan kompatibilitas aplikasi tercatat.")
print("BATAS: pemeriksaan ini tidak menguji kernel, driver, boot, atau perangkat nyata.")
