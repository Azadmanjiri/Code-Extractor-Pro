<div dir="rtl">

<p align="center">
  <img src="ui/logo.png" width="120" alt="لوگوی Code Extractor Pro">
</p>

<h1 align="center">Code Extractor Pro</h1>

<p align="center">
  کل پروژه — یا حتی یک فایل — را به یک سند مرتب تبدیل کن و بده به مدل هوش مصنوعی.
</p>

<p align="center">
  <b><a href="README.md">English documentation</a></b>
</p>

---

## دانلود و نصب

روی سیستم‌عامل خودت کلیک کن؛ لینک‌ها همیشه به آخرین نسخه اشاره می‌کنند و قدیمی نمی‌شوند:

| سیستم‌عامل | فایل نصب | توضیح |
| --- | --- | --- |
| **ویندوز ۱۰/۱۱ (۶۴ بیتی)** | [**CodeExtractorPro-windows-x64-setup.exe**](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-windows-x64-setup.exe) | پیشنهادی — نصب برای کاربر جاری، بدون نیاز به دسترسی ادمین |
| ویندوز (MSI) | [CodeExtractorPro-windows-x64.msi](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-windows-x64.msi) | مناسب نصب سازمانی |
| **مک (Intel و Apple Silicon)** | [**CodeExtractorPro-macos-universal.dmg**](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-macos-universal.dmg) | نسخه Universal |
| **لینوکس (۶۴ بیتی)** | [**CodeExtractorPro-linux-x86_64.AppImage**](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-linux-x86_64.AppImage) | بدون نصب، فقط اجرا |
| لینوکس (دبیان/اوبونتو) | [CodeExtractorPro-linux-amd64.deb](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-linux-amd64.deb) | `sudo apt install ./CodeExtractorPro-linux-amd64.deb` |

### نکته‌های اولین اجرا

فایل‌های نصب هنوز امضای دیجیتال ندارند، پس سیستم‌عامل یک بار هشدار می‌دهد:

- **ویندوز:** اگر SmartScreen پیام *«Windows protected your PC»* داد، روی **More info** و بعد **Run anyway** بزن.
- **مک:** اگر Gatekeeper اجازه نداد، روی برنامه راست‌کلیک کن → **Open** → **Open**. یا یک‌بار این دستور را بزن:
  ```bash
  xattr -dr com.apple.quarantine "/Applications/Code Extractor Pro.app"
  ```
- **لینوکس (AppImage):** اول اجازه اجرا بده:
  ```bash
  chmod +x CodeExtractorPro-linux-x86_64.AppImage
  ./CodeExtractorPro-linux-x86_64.AppImage
  ```

## برنامه چه‌کار می‌کند؟

وقتی از یک مدل هوش مصنوعی می‌خواهی پروژه‌ات را تغییر دهد، اول باید کدها را به او بدهی. انجام دستی این کار یعنی باز کردن ده فایل، کپی کردن تک‌تک و ساختن جداکننده. این برنامه همان کار را یک‌جا انجام می‌دهد:

1. یک **پوشه پروژه** (یا یک فایل) را انتخاب کن — با Browse یا Drag & Drop.
2. مشخص کن **کدام پسوندها** داخل خروجی باشند و **کدام پوشه‌ها** نادیده گرفته شوند.
3. فرمت خروجی را انتخاب کن: **txt**، **json** یا **md**.
4. روی **Start Extraction** بزن. نتیجه یک فایل است که همه‌ی فایل‌های انتخاب‌شده را با مسیر نسبی‌شان در خود دارد.

### امکانات

- **حالت پروژه یا فایل تکی** — پوشه را بازگشتی می‌گردد یا فقط یک فایل را می‌گیرد.
- **فیلتر پسوندها** — ۳۴ پسوند پیش‌فرض (`.py`، `.ts`، `.tsx`، `.rs`، `.go`، `.java`، `.vue` و…) به‌صورت چیپ؛ انتخاب همه / پاک کردن همه / بازگشت به پیش‌فرض. فایل‌های خاصی مثل
  `Dockerfile`، `Makefile`، `.gitignore` و `.env.example` همیشه گرفته می‌شوند.
- **پوشه‌های حذف‌شده** — `node_modules`، `.git`، `venv`، `target`، `dist`، `build` و… به‌صورت پیش‌فرض رد می‌شوند؛ هر نام دیگری هم می‌توانی اضافه یا حذف کنی. پوشه‌ها و فایل‌های مخفی (با نقطه) فقط اگر گزینه‌ی
  *Include hidden files* را تیک بزنی داخل خروجی می‌آیند.
- **سه فرمت خروجی** — متن خوانا (txt)، ساختار JSON برای اسکریپت‌ها، یا Markdown با بلوک کد.
- **پیشرفت زنده** — نوار پیشرفت، پیش‌نمایش فایل‌های در حال پردازش، زمان طی‌شده، زمان باقی‌مانده و پنل آمار (تعداد فایل، حجم، نوع فایل‌ها، زمان پردازش، حافظه، خطاها).
- **توقف موقت، ادامه و لغو** — هر لحظه می‌توانی پردازش طولانی را Pause یا Cancel کنی.
- **پروژه‌های ذخیره‌شده** — مسیر، حالت، پسوندها، پوشه‌های حذف‌شده و فرمت را با یک نام ذخیره کن و بعداً از منوی
  *Quick Load Project* در تب Input بارگذاری کن.
- **تب Log** — پیام‌های زمان‌دار info/warning/error با جستجو، فیلتر سطح، کپی و خروجی متنی.
- **کمکی‌های خروجی** — کپی کردن فایل خروجی در کلیپ‌بورد (تا ۱ مگابایت اول، همراه با پیام کوتاه‌سازی)، باز کردن پوشه‌ی خروجی و دسترسی سریع به خروجی‌های اخیر.
- **آیکون Tray** — بستن پنجره برنامه را به Tray می‌فرستد؛ Tooltip درصد پیشرفت را نشان می‌دهد، دابل‌کلیک پنجره را برمی‌گرداند و پس از پایان یا خطا یک نوتیفیکیشن دسکتاپ نمایش داده می‌شود.
- **آفلاین و خصوصی** — هیچ داده‌ای از سیستم خارج نمی‌شود: نه اینترنت، نه تله‌متری، نه حساب کاربری.

## تنظیمات کجا ذخیره می‌شوند؟

دو فایل JSON ساده در پوشه‌ی خانه‌ی کاربر:

| سیستم‌عامل | مسیر |
| --- | --- |
| ویندوز | `%USERPROFILE%\.code_extractor_pro\` |
| مک | `~/.code_extractor_pro/` |
| لینوکس | `~/.code_extractor_pro/` |

- `settings.json` — پسوندها، پوشه‌های حذف‌شده، فرمت خروجی، خروجی‌های اخیر و گزینه‌ها.
- `projects.json` — پروژه‌های ذخیره‌شده.

فایل‌های خروجی هر جا که خودت در کادر *Output* تعیین کنی نوشته می‌شوند.

## ساخت از سورس

پیش‌نیازها: [Rust](https://rustup.rs)، [Node.js](https://nodejs.org) ۱۸ به بالا و
[وابستگی‌های Tauri](https://tauri.app/start/prerequisites/) برای سیستم‌عاملت (روی لینوکس علاوه بر
`libwebkit2gtk-4.1-dev`، بسته‌ی `libayatana-appindicator3-dev` هم لازم است چون برنامه آیکون Tray دارد).

```bash
git clone https://github.com/Azadmanjiri/Code-Extractor-Pro.git
cd Code-Extractor-Pro
npm install
npm run tauri dev      # اجرای حالت توسعه
npm run tauri build    # ساخت فایل نصب در target/release/bundle/
cargo test             # تست‌های واحد ماژول‌های scanner، config و projects
```

این مخزن از چیدمان flat تائوری استفاده می‌کند: `Cargo.toml`، `tauri.conf.json`، `src/`، `ui/` و `icons/` همه در ریشه‌ی مخزن هستند.

## ساخت نسخه انتشار (Release)

با هر تگ `v*`، اکشن‌های گیت‌هاب به‌صورت خودکار فایل‌های نصب ویندوز، مک و لینوکس را می‌سازند و در یک Release با نام‌های ثابت منتشر می‌کنند — همین باعث می‌شود لینک‌های دانلود بالا همیشه کار کنند.

```bash
# نسخه را در دو فایل به‌روزرسانی کن:
# tauri.conf.json ، Cargo.toml
git tag v2.0.1
git push origin v2.0.1
```

## مجوز

تحت [Apache License 2.0](LICENSE).

</div>
