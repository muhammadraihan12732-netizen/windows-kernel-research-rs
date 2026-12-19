# KernelLab Studio (Web Frontend + Insights API)

KernelLab Studio adalah penambahan opsional di atas `lab-backend`. Dashboard
lama di `gui/` tetap disajikan di `/` tanpa perubahan perilaku; Studio berada di
`/studio/`.

## Menjalankan

```powershell
cargo run -p lab-backend
```

Lalu buka:

- `http://127.0.0.1:8787/` — dashboard lama
- `http://127.0.0.1:8787/studio/` — KernelLab Studio

Tes frontend (pure helper, tanpa browser):

```powershell
cd web
npm test
```

## Arsitektur

| Bagian | Lokasi | Peran |
| --- | --- | --- |
| Backend insights | `crates/lab-backend/src/insights.rs` | Analisis findings, analytics, search, report builder/markdown |
| Routing API | `crates/lab-backend/src/api.rs` | Validasi query dan endpoint GET baru |
| Asset allowlist | `crates/lab-backend/src/assets.rs` | Menyajikan file `web/*` di `/studio/*` |
| Frontend | `web/index.html`, `web/styles.css`, `web/app.js` | SPA tanpa build step (ES modules) |
| Helper murni | `web/format.js`, `web/charts.js` | Formatting, validasi IOCTL, SVG chart builders |
| Tes frontend | `web/tests/*.test.mjs` | `node --test` |

## Endpoint baru (semuanya GET, read-only, loopback-only)

### `GET /api/findings`

Menjalankan deteksi `module-05-memory-forensics` terhadap evidence sintetis dan
`trusted_drivers.json`, lalu mengembalikan findings, skor, dan hitungan severity.

Query opsional:

- `severity=critical|high|medium|low|informational`
- `rule=MEM-001` (dan rule lain)
- `q=teks` (pencarian case-insensitive pada finding)

Contoh respons (ringkas):

```json
{
  "case_id": "LAB-WIN-005",
  "overall_score": 45,
  "score_interpretation": "HIGH_REVIEW_PRIORITY",
  "counts": { "critical": 0, "high": 2, "medium": 1, "low": 1, "informational": 0, "total": 4 },
  "total_count": 4,
  "filtered_count": 4,
  "findings": []
}
```

### `GET /api/analytics`

Mengembalikan distribusi severity, sumber proses, status signature driver,
sumber kernel module, protokol/state jaringan, total ukuran module/driver, pohon
proses (`process_tree`), dan daftar PID scan-only (`unlinked_pids`).

### `GET /api/search?q=<kata>`

Pencarian case-insensitive (2–128 karakter) pada proses, scanned processes,
driver, kernel module, koneksi jaringan, dan modul riset. Hasil dibatasi 60 hit
dengan flag `truncated`.

### `GET /api/report`

Mengembalikan `AnalysisReport` JSON dari `module-05-memory-forensics`.

- `GET /api/report?format=markdown` mengembalikan `text/markdown; charset=utf-8`.

## Keamanan

- Semua endpoint baru memakai router GET-only yang sama; method lain mendapat `405`.
- Validasi query menolak parameter duplikat, severity/format tidak dikenal, dan
  query terlalu panjang.
- Asset Studio hanya yang terdaftar di allowlist `assets.rs` (`/studio`,
  `/studio/`, `/studio/index.html`, `/studio/styles.css`, `/studio/app.js`,
  `/studio/format.js`, `/studio/charts.js`).
- Frontend tidak memakai inline script/style sehingga tetap cocok dengan header
  CSP backend (`default-src 'self'`).
- Semua data dinamis di-escape sebelum masuk `innerHTML`.
- Tidak ada pengumpulan data live, pemuatan driver, atau komunikasi ke device.
