# Pixia 1.0.0 — release notes (unsigned)

## فارسی

Pixia ۱.۰.۰ با هستهٔ Rust، ویرایشگر Svelte 5، و پنج قالب کامل قابل‌بازی عرضه می‌شود.
این نسخه خروجی مستقل و آفلاین HTML5 دارد: فایل `pixia-1.0.0-html5.zip` را باز کنید و
`index.html` را در مرورگر باز کنید؛ ویرایشگر، قالب‌ها، اجرای بازی و خروجی HTML5 بدون
اینترنت و بدون سرور کار می‌کنند.

فایل‌های انتشار:
- `pixia-1.0.0-html5.zip` — بستهٔ کامل و تک‌فایلی ویرایشگر/موتور HTML5 (آفلاین، `index.html`).
- `pixia-1.0.0-desktop-wrapper-unsigned.zip` — بستهٔ پوشش دسکتاپ Tauri 2 برای بازی نمونه
  (هستهٔ HTML5 یکسان بایت‌به‌بایت + سورس پوشش دسکتاپ)؛ **نصب‌کنندهٔ کامپایل‌شده نیست** و
  برای ساخت نصب‌کننده باید با `cargo tauri build` روی سیستم خودتان ساخته شود.
- `manifest.json` و `checksums.sha256` — فهرست فایل‌های واقعی با اندازه و SHA-256 (`signed: false`).
- همین یادداشت‌های انتشار.

محدودیت‌های صادقانه: نصب‌کننده‌های امضاشدهٔ دسکتاپ/اندروید و انتشار در فروشگاه‌ها به
ابزار و کلید امضای مالک نیاز دارند و در این مخزن نیستند؛ بسته‌های CC0 خارجی برای دانلود
در نسخهٔ بعدی موکول شده‌اند؛ زیرمجموعه‌سازی گلیف فونت‌ها هنوز از زنجیرهٔ fallback کامل
استفاده می‌کند. کلید امضا هیچ‌وقت داخل مخزن نیست.

## English

Pixia 1.0.0 ships Rust cores, a Svelte 5 editor and five complete playable templates.
This release includes a real standalone offline HTML5 output: unzip
`pixia-1.0.0-html5.zip` and open `index.html` in a browser — the editor, templates,
Play mode and HTML5 export work offline with no server or network.

Release files:
- `pixia-1.0.0-html5.zip` — complete single-file HTML5 editor/runtime bundle (offline `index.html`).
- `pixia-1.0.0-desktop-wrapper-unsigned.zip` — unsigned Tauri 2 desktop wrapper bundle for the
  sample game (byte-identical HTML5 core + desktop wrapper source); **not a compiled installer** —
  build native installers with `cargo tauri build` on your own toolchain.
- `manifest.json` and `checksums.sha256` — real file list with sizes and SHA-256 (`signed: false`).
- These release notes.

Honest limits: signed desktop/Android installers and store publishing need the owner's
toolchain and signing keys and are not in this repository; external CC0 download packs are
deferred; font glyph subsetting still uses full-font fallback chains. Signing keys never
live in this repository.
