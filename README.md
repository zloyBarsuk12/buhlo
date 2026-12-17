# БУХЛО (BUHLO) v0.8.0

**БУХЛО (`BUHLO`, от `zloyBarsuk12`)** — высокопроизводительный форк слоя совместимости Xbox Series для Windows x64 (и экспериментально Linux) на базе `skuza-oss/vodka` v0.7.7 и `larp`. Релиз **v0.8.0** включает полный ребрендинг (`buhlo.exe`, `buhlo-launcher.exe`), **22 исправления критических ошибок и вылетов**, **9 исправлений утечек RAM/VRAM** и **7 модернизаций производительности**.

**БУХЛО (`BUHLO` v0.8.0, by `zloyBarsuk12`)** is a hardened, high-performance standalone Windows x64 (and experimental Linux) fork of `skuza-oss/vodka` v0.7.7 (`larp`), an Xbox Series compatibility layer. It runs the title from your own supplied copy with a focus on higher frame rates, rock-solid 8 GB+ VRAM stability, zero data-loss save management, and effortless PC setup.

**This repository and its release archives contain no original game files, game code, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the Xbox Series title. The project is independent of the game's developer and publisher. Replacement HLSL shaders in `shaders/replace/` are written by hand or adapted from the layer's own shader translation output.

---

## Что нового в БУХЛО v0.8.0 / Highlights Over Upstream v0.7.7

- **22 исправления ошибок и вылетов / 22 Bug & Crash Fixes:**
  - **Сохранения без потерь (`save_import.rs`):** выборочный импорт слотов сохраняет глобальный контейнер `Player` и прочие не-`SARC` данные активного профиля, устраняет сбой `AlreadyExists` на пустых/незавершённых папках `SARC*` и учитывает регистронезависимость NTFS на Windows.
  - **Проверка цифровой подписи драйверов/рантаймов (`scripts/get-runtimes.ps1`):** корректная проверка `SimpleName` сертификатов Authenticode для AMD (`Advanced Micro Devices, Inc.`), NVIDIA, Intel и Microsoft с защитой от поддельных префиксов.
  - **Безопасная настройка файла подкачки (`checks.rs`):** автоисправление `PagingFiles` больше не затирает файлы подкачки на других дисках (`D:`, `E:`), а переводит существующие тома в режим `System Managed (0 0)`.
  - **Изоляция файловых блокировок и открытие путей (`lease.rs`, `desktop.rs`):** защита от наследования эксклюзивных `share_mode(0)` дескрипторов дочерними процессами при параллельных проверках и переход с `explorer.exe` на Win32 `ShellExecuteW` (корректно открывает пути с `,` и `=`).
  - **Синхронизация настроек лаунчера (`controls.ts`, `settings.ts`):** исправлено значение `Auto` (`default`) для `Perf Alerts`, добавлена валидация диапазонов числовых параметров запуска и автоматический откат состояния UI при ошибке записи на диск.
  - **Стабильность ядра (`buhlo.exe`):** 15 исправлений в подсистемах DirectStorage, D3D12 дескрипторов/барьеров, аудиопотоков, ввода и загрузчика PE.
- **9 исправлений утечек памяти / 9 RAM & VRAM Leak Fixes:** устранены утечки системной памяти и видеопамяти в пулах RT BLAS/TLAS, временных буферах загрузки, кэшах декомпрессии DirectStorage, состояниях апскейлеров/Streamline и списках команд D3D12 при длительных игровых сессиях.
- **7 модернизаций производительности + Спец-профиль Ryzen 7 7800X3D & RTX 5080 / Hardware-Specific Tuning:**
  - **NVIDIA Blackwell (RTX 5080, 16 ГБ GDDR7, PCIe 5.0 x16 ReBAR):** динамическая активация `D3D12_HEAP_TYPE_GPU_UPLOAD` вплоть до резерва 2.5 ГБ свободной VRAM (вместо порога 12 ГБ, отключавшего ReBAR в игре на 16 ГБ картах), поддержка DLSS 4 Multi Frame Generation (2×/3×/4×), Blackwell `-Od` теневой вариант и автокомпакция RT BLAS.
  - **AMD Zen 4 + 3D V-Cache (Ryzen 7 7800X3D, 96 МБ L3, AVX-512):** 512-битные `AVX-512BW` (`_mm512_cmpeq_epi8_mask`, 64 байт/инструкцию) ядра сравнения буферов `shadow.rs`, 512-битные `AVX-512F` (`__m512d` / `__m512`) ядра декодирования аудио XMA2 (`fft_avx512`, `window_avx512`), `AVX-512VNNI` Adler-32 + `BMI2` в `libdeflate` (`/O2`), автоопределение 3D V-Cache (`L3 >= 64 МБ`) с расширением `inflate_cache` до 768–1024 МБ и отдельный релизный билд **`buhlo-7800x3d-rtx5080-win64.zip`**, скомпилированный с `-C target-cpu=znver4` и полным Fat-LTO!
- **Бесшовная совместимость / Seamless Migration:** автоматический подхват существующих установок (`vodka.exe`, `larp.exe`, `vodka-portable.txt`), кэшей шейдеров и сохранений; обновления проверяются исключительно из официального репозитория [`zloyBarsuk12/buhlo`](https://github.com/zloyBarsuk12/buhlo/releases).

---

## Требования / System Requirements

- **GPU:** **NVIDIA GeForce RTX 2000+** or **AMD Radeon RX 6000+ (RDNA 2+)** with **8 GB+ VRAM** and hardware DirectX Raytracing (DXR), Direct3D 12 Enhanced Barriers, Shader Model 6.6, Resource Binding Tier 3, and 32-lane wave support. *(NVIDIA RTX on Windows is the primary tested configuration; AMD Radeon support is experimental.)*
- **CPU & OS:** Windows 10 / 11 x64 on an **x86-64-v3** processor (AVX2, BMI1/2, FMA). For experimental Linux support via Proton / Wine + `vkd3d-proton`, see [`linux/README.md`](linux/README.md).
- **Runtimes:** Microsoft Direct3D 12 Agility SDK `1.620.2` beside `buhlo.exe` (installed in one click from the **System → Components** tab in `buhlo-launcher.exe` or via `scripts\get-runtimes.ps1`), plus optional DLSS, Streamline, Universal MFG-Unlocker, FidelityFX (FSR), Intel XeSS, and SDL3.

---

## Быстрый старт / Quick Start

### 1. Установщик или портативный архив / Installer or Portable ZIP

- **Установщик Windows (без прав администратора) / Per-user Windows Installer:**
  Скачайте `BUHLO-Setup.exe` и `SHA256SUMS.txt` со страницы [Releases](https://github.com/zloyBarsuk12/buhlo/releases), проверьте хеш:
  ```powershell
  Get-FileHash -Algorithm SHA256 .\BUHLO-Setup.exe
  ```
  и запустите установщик (устанавливает `buhlo-launcher.exe` и `buhlo.exe` в `%LOCALAPPDATA%\БУХЛО`).

- **Портативная версия / Portable Archives:**
  - **`buhlo-7800x3d-rtx5080-win64.zip`** *(Special Edition — AMD Zen 4 `znver4` AVX-512 Fat-LTO + NVIDIA Blackwell RTX 5080 16 GB GDDR7 ReBAR)* — максимальная производительность специально для **Ryzen 7 7800X3D + RTX 5080** (и других Zen 4/5 процессоров с AVX-512).
  - **`buhlo-win64.zip`** *(Universal `x86-64-v3` + runtime AVX-512 dispatch)* — универсальная сборка для любых современных процессоров с AVX2/FMA (совместима со встроенным автообновлением лаунчера).

  Скачайте нужный ZIP-архив и `SHA256SUMS.txt`, проверьте SHA-256:
  ```powershell
  Get-FileHash -Algorithm SHA256 .\buhlo-7800x3d-rtx5080-win64.zip
  ```
  и распакуйте весь архив целиком (включая папку `shader-replace\`) в отдельную доступную для записи папку вне каталога игры.
  Чтобы хранить конфигурацию лаунчера рядом с исполняемым файлом, создайте пустой файл `buhlo-portable.txt` рядом с `buhlo-launcher.exe` до первого запуска (также поддерживается legacy-маркер `vodka-portable.txt`).

### 2. Графический лаунчер / Desktop Launcher (`buhlo-launcher.exe`)

1. Запустите `buhlo-launcher.exe` (держите его в одной папке с `buhlo.exe` и `shader-replace\`).
2. На вкладке **Играть (Play)** укажите папку с дампом игры (`game_scarlett_master.exe`), при необходимости импортируйте сохранения и запустите **Подготовку шейдеров (Prepare Shaders)**.
3. На вкладке **Система (System)** установите рекомендованные компоненты (**Agility SDK**, **DLSS**, **Streamline**, **FSR**, **SDL3**) и примените рекомендации для ПК (профиль NVIDIA, файл подкачки, HAGS, выбор высокопроизводительного GPU).
4. Быстрые настройки апскейлера (DLSS / FSR / XeSS / TAAU), генерации кадров (DLSS FG 2×–4× с встроенным MFG-Unlocker для RTX 20/30/40/50, FSR FG, XeSS FG), профилей **Series S** / **Series X**, HDR10, Ultrawide (21:9 / 32:9 / 16:10) и переназначения клавиш доступны прямо в лаунчере и по клавише **`F10`** в игре (`F9` — оверлей производительности, `F11` — уведомления `Perf Alerts`).

### 3. Запуск из командной строки / Command-Line Usage (`buhlo.exe`)

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline,MFG,FSR,SDL3
$env:LARP_DLSS_PATH = Join-Path $PWD.Path 'dlss'
$env:LARP_STREAMLINE_DIR = Join-Path $PWD.Path 'streamline'
$env:LARP_MFG_UNLOCKER = Join-Path $PWD.Path 'mfg\MFGUnlocker.dll'
$env:LARP_FSR_PATH = Join-Path $PWD.Path 'fsr'
$env:LARP_RESOLUTION = '1920x1080'
$env:LARP_FRAME_RATE = '60'

# Предварительная компиляция шейдеров и конвейеров / Offline shader & PSO preparation
.\buhlo.exe prepare-shaders 'F:\Games\Xbox Series Title' --pipelines

# Просмотр активных путей data и cache / Show active data & cache directories
.\buhlo.exe config

# Запуск игры / Launch gameplay
.\buhlo.exe run 'F:\Games\Xbox Series Title\game_scarlett_master.exe' --execute --console series-s
```

### 4. Linux (Экспериментально / Experimental)

Распакуйте `buhlo-linux-x86_64.tar.gz`, перейдите в каталог `buhlo` и запустите нативный Tauri-лаунчер `./buhlo-launcher` (требуются GTK 3, WebKitGTK 4.1, `umu-launcher` + GE-Proton 11-16+ / Proton Experimental либо настроенный 64-битный префикс Wine с `vkd3d-proton` и `DXVK`). Подробная документация — в [`linux/README.md`](linux/README.md).

---

## Сборка из исходного кода / Build from Source

Требуются:
- Rust (версия зафиксирована в `rust-toolchain.toml`, устанавливается через `rustup`)
- Visual Studio Build Tools (C++ x64 workload + Windows 10/11 SDK)
- DirectX Shader Compiler (`dxc.exe` x64 в Windows SDK / Vulkan SDK или через переменную `DXC`)
- Node.js 24+, `pnpm` 11+ и Microsoft Edge WebView2 Runtime
- NSIS 3.x (`makensis.exe`, опционально — для сборки `BUHLO-Setup.exe`)

Проверка тестов (не требует игровых файлов):

```powershell
.\scripts\check.ps1                   # Ядро + лаунчер (Runtime + Launcher)
.\scripts\check.ps1 -Scope Runtime    # Только Rust-ядро и крейты
.\scripts\check.ps1 -Scope Launcher   # Только веб-интерфейс, локализации и Tauri-лаунчер
.\scripts\tests\build-release.ps1     # Офлайн-проверка упаковки релиза
.\scripts\tests\get-runtimes.ps1      # Офлайн-проверка загрузки и Authenticode
```

Сборка полного релиза (`dist\buhlo-win64\`, `dist\buhlo-win64.zip`, `dist\BUHLO-Setup.exe`, `dist\SHA256SUMS.txt`):

```powershell
.\scripts\build-release.ps1
# Для локальной тестовой сборки без инсталлятора и с незакоммиченными правками:
.\scripts\build-release.ps1 -SkipInstaller -AllowDirty
```

Скрипт собирает `buhlo.exe` с `-C target-cpu=x86-64-v3` и Fat LTO, компилирует HLSL-замены в `shader-replace\`, вшивает единый идентификатор сборки `BUHLO-BUILD-ID:<commit12>-<timestamp>;` в `buhlo.exe` и `buhlo-launcher.exe`, проверяет его до и после упаковки и записывает контрольные суммы `SHA256SUMS.txt`.

---

## Лицензия и благодарности / License and Credits

**БУХЛО (`buhlo`)** распространяется на условиях лицензии **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. Сторонние компоненты сохраняют оригинальные лицензии и уведомления об авторских правах (см. [`LICENSE`](LICENSE), `crates/larp-gpu/d3d12ma/LICENSE.txt`, `crates/larp-ultrawide/CREDITS.txt` и [раздел 6 GPLv3](https://www.gnu.org/licenses/gpl-3.0.html#section6)). При распространении бинарных сборок обязательно предоставляйте полный соответствующий исходный код (включая скрипты сборки, исходники шейдеров и лаунчера).

Проект основан на труде следующих авторов и проектов с открытым исходным кодом:

- **[VODKA (`skuza-oss/vodka`)](https://github.com/skuza-oss/vodka)** от **skuza** и участников сообщества — непосредственная кодовая база, архитектура D3D12/шейдерного кэша, Tauri-лаунчер, 13 локализаций, профили настроек и оптимизации v0.1.0–v0.7.7 (см. полную историю в [`CHANGELOG.md`](CHANGELOG.md)).
- **[larp (`larpcity/larp`)](https://github.com/larpcity/larp)**, **[CNF-larp](https://github.com/roystonfernz21/CNF-larp-GTA-6)** и **[Community Enhanced larp (`gamingwithhomie/larp`)](https://github.com/gamingwithhomie/larp)** — базовый слой совместимости Xbox Series, загрузчик PE/HLE, транслятор шейдеров VSH5 → DXIL и многочисленные исправления совместимости.
- **[VIctory (`Marvisak/VIctory`)](https://github.com/Marvisak/VIctory)** и **[XCL (`ivall/xcl`)](https://github.com/ivall/xcl)** — оригинальный слой совместимости и исследования поведения тайтла.
- **[VI-Ultrawide (`outcome/VI-Ultrawide`)](https://github.com/outcome/VI-Ultrawide)** от **outcome** — встроенная поддержка ультрашироких (21:9, 32:9, 16:10) и произвольных разрешений с масштабированием HUD (`crates/larp-ultrawide`).
- **[D3D12 Memory Allocator (`GPUOpen-LibrariesAndSDKs/D3D12MemoryAllocator`)](https://github.com/GPUOpen-LibrariesAndSDKs/D3D12MemoryAllocator)** от **Advanced Micro Devices, Inc. (AMD)** — аллокатор видеопамяти Direct3D 12 (MIT License, `crates/larp-gpu/d3d12ma`).
- **[vodka-rdna (`VGLALALA/vodka-rdna`)](https://github.com/VGLALALA/vodka-rdna)**, **[Darner (`TrustNo1/Darner`)](https://git.gtahub.st/TrustNo1/Darner)**, **[Tequila (`recompdev/tequila`)](https://github.com/recompdev/tequila)**, **[Whiskey (`nerofrizzy/Whiskey`)](https://github.com/nerofrizzy/Whiskey)**, **[OceanDrive (`SpaYco/OceanDrive`)](https://oceanport.site/SpaYco/OceanDrive)**, **GIMZZY**, **DropItLikeItsHot**, **MiniXS**, **Boxon**, а также **[Universal MFG-Unlocker (`dashdogy/MFG-Unlocker`)](https://github.com/dashdogy/MFG-Unlocker)** — портированные улучшения рендеринга, RDNA-совместимости, управления мышью и клавиатурой, звука, планировщика потоков и диагностики.
