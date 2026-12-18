# HANDOVER: Проект БУХЛО (`BUHLO` v0.8.1 → v0.8.2) — Контекст для агента на Рабочем ПК (`i9-12900KF + RTX 4070`)

> [!IMPORTANT]
> Этот документ предназначен для ИИ-ассистента (Claude / Antigravity) на **рабочем ПК пользователя** (`Intel Core i9-12900KF + NVIDIA GeForce RTX 4070 12 ГБ + 32" 4K OLED`).
> Он объединяет актуальное состояние опубликованного релиза **`v0.8.1`** (`3f0e36fc4236`), карту уже собранного портативного комплекта игры и лаунчера на переносном диске **`<ДИСК>:\GTA6\BUHLO`**, результаты построчного код-ревью `v0.8.1` от Claude и готовое техническое задание на сборку и публикацию **`v0.8.2`** прямо с рабочего ПК.

---

## 1. Паспорт проекта и текущее состояние репозитория

- **Репозиторий:** https://github.com/zloyBarsuk12/buhlo (ветка `main`, лицензия `GPL-3.0-or-later`)
- **Текущий опубликованный релиз:** **`v0.8.1`** — https://github.com/zloyBarsuk12/buhlo/releases/tag/v0.8.1
  - **Тег `v0.8.1`:** коммит `3f0e36fc423614dd2e665f8724d1ec8e3eee357d` (`BUHLO-BUILD-ID:3f0e36fc4236-20261217235105;`)
  - **Ассеты релиза `v0.8.1`:**
    1. `buhlo-win64.zip` (`x86-64-v3` Fat-LTO — **целевой бинарник для этого рабочего ПК `i9-12900KF`**)
    2. `buhlo-7800x3d-rtx5080-win64.zip` (`znver4` Fat-LTO — целевой бинарник для домашнего ПК `Ryzen 7 7800X3D + RTX 5080`)
    3. `SHA256SUMS.txt`
- **Предыдущая документация в репозитории:**
  - `docs/HANDOVER-BUHLO-v0.8.0.md` — архитектура крейтов, список изменений `v0.8.0` над `skuza-oss/vodka v0.7.7` (`6a4f304`) и **4 жёстких контрактных инварианта** (Раздел 5).
  - `docs/HANDOVER-BUHLO-v0.8.1.md` — отчёт о переходе `v0.8.0 → v0.8.1` *(см. уточнения код-ревью Claude ниже в Разделе 3 — ориентироваться следует на уточнённые формулировки из настоящего документа)*.

---

## 2. Рабочий ПК и готовый портативный комплект на переносном диске (`GTA6`)

### Железо рабочего ПК
| Компонент | Спецификация | Особенности для движка и сборки |
|---|---|---|
| **CPU** | **Intel Core i9-12900KF** | Гибридная архитектура **Alder Lake**: **8 P-ядер** (16 потоков) + **8 E-ядер** (8 потоков) = **24 логических потока**, 30 МБ L3. Целевой профиль компиляции рантайма: `-C target-cpu=x86-64-v3` (`BUHLO-CPU:x86-64-v3;`). |
| **GPU** | **NVIDIA GeForce RTX 4070** | Архитектура **Ada Lovelace (AD104)**, **12 ГБ GDDR6X** (доступный DXGI-бюджет ~10.2–10.5 ГБ). Нативная поддержка **DLSS Frame Generation `2×`** через аппаратный Optical Flow без `MFGUnlocker.dll` (`useMfgUnlocker: false`). |
| **RAM** | **32 ГБ ОЗУ** | При сборке Fat-LTO следить за свободным местом на SSD под `CARGO_TARGET_DIR` (требуется ~20–25 ГБ). |
| **Монитор** | **32″ `3840×2160` (16:9) 4K OLED** | `HDR10 On`, без `larp-ultrawide` (`ultrawide: false`, стандартный 16:9 режим из `TITLE_SIZES`). |

### Что уже лежит на переносном диске (`H:\GTA6\` — буква может отличаться, если Windows назначит другую)
- **`<ДИСК>:\GTA6\Game\`** — полная папка игры (`game_scarlett_master.exe`, билд `1.0.2.1`).
- **`<ДИСК>:\GTA6\BUHLO\`** — полностью автономная портативная установка `v0.8.1` под рабочий ПК:
  - `buhlo-portable.txt` — включает портативный режим лаунчера (конфиг `launcher-config.json` и `logs\` хранятся прямо в `<ДИСК>:\GTA6\BUHLO\`, не трогая `%APPDATA%`).
  - **`Run-Work-PC.cmd`** — скрипт первого запуска: автоматически определяет текущую букву `<ДИСК>:` и переписывает `paths` (`gameDir`, `larpExe`, `dataDir`, `cacheDir`) в `launcher-config.json`, после чего запускает `buhlo-launcher.exe`.
  - `buhlo.exe` (`x86-64-v3` `v0.8.1`), `buhlo-launcher.exe` (`v0.8.1`), `shader-replace\` (все 183 файла).
  - Все проверенные внешние рантаймы: `D3D12\`, `SDL3.dll`, `dlss\`, `dlss-int8\`, `dlss-nr-compat\`, `streamline\`, `mfg\`, `ultrawide\`.
  - `data\7952987A\` — перенесённые сохранения с домашнего ПК и `settings.ini`, настроенный под `RTX 4070 12 ГБ + 4K OLED` (`3840x2160`, `DLSS Performance` + `RCAS 0.3`, `DLSS FG 2x`, `frame_rate = 60`, `ray_reconstruction = off`, `hdr = on`, `hdr_black_level = 40`, `hdr_paper_white = 120`, `keptMipsMb = 512`, `mipBias = -0.35`, `rainFix = true`, `draw_scale = 80%`, `crowd_density = 75%`, `traffic_density = 85%`).
  - `cache\` — предкомпилированный с домашнего ПК **GPU-независимый кэш ~4.3 ГБ** (`cache\shaders\00..ff` с готовыми DXIL-шейдерами + `cache\pipelines\{created-shaders.bin, created-pipelines.bin, drawn-pipelines.txt, quad-pipelines.txt}` + `cache\images\`). Папка `pipelines\blobs\` от RTX 5080 намеренно не копировалась, чтобы RTX 4070 при первом старте быстро скомпилировала собственные драйверные Ada PSO напрямую из готового DXIL без долгой трансляции DXBC→DXIL.
  - **`launcher-dist-prebuilt.zip`** — резервная копия собранного фронтенда `launcher/dist/` (`v0.8.1`). Если на рабочем ПК не установлен `pnpm` и вы не меняете TypeScript-код `launcher/src/`, распакуйте этот архив в `<клон_репо>\launcher\dist\`, и `scripts\build-release.ps1` автоматически подхватит его! *(Если меняете `launcher/src/**`, обязательно используйте `pnpm install --frozen-lockfile && pnpm test && pnpm run build`).*

---

## 3. Точное резюме правок `v0.8.1` и результаты код-ревью Claude

В `v0.8.1` (`3f0e36fc4236`) были исправлены GPU TDR (`0x887A0006`), полноэкранный 32:9 (`5120×1440`) на домашнем ПК и добавлен выбор `znver4` / `x86-64-v3` в апдейтере. По итогам построчного аудита Claude зафиксирована **точная картина в коде** (без неточностей первого отчёта):

1. **Фикс TLAS TDR (`descriptor.rs`, `rt.rs`):** возврат `view_slot_freeing` и идемпотентного `.get(&slot).copied()` в `rt::size_copied` к поведению `v0.7.7` (`6a4f304`) закрыл реальную дыру `v0.8.0`: `rt::forget_handle` передаёт аренду TLAS в `host::retire`, но `view_slot_freeing` вызывался *до* обнуления слота, когда отложенный список команд был **уже записан, но ещё не отправлен** на GPU (`retire` не видел этот будущий сабмит и освобождал TLAS раньше времени). Откат **не возвращает утечку C.8**, так как `descriptor/host.rs:1799, 1833, 2788, 2929` штатно вызывают `rt::forget_handle` при реальном обнулении/перезаписи слота. *(Для 100% инструментальной верификации при любых будущих правках RT/дескрипторов в движке уже есть DRED: `LARP_D3D12_DRED=1`, `host.rs:2704, 13767`).*
2. **Откат `promote_uav_shadows` (`shadow.rs`, `host.rs`) и `upload_buffer` (`staging.rs`, `host.rs`):** `staging.rs` и `HostList::upload` возвращены на `upload_buffer` (`dynamic_upload_buffer` остался в `host.rs:4474, 5764`), а в `vendor.rs` для `gpu_upload_relaxed_headroom` сейчас стоит условие `!wine && matches!(family, GpuFamily::NvidiaBlackwell)`.
3. **`PLACED_TEXTURES` (`resource.rs:3261–3268`):** возвращён к append-only режиму `v0.7.7`. **Важно:** вопреки ошибочной фразе в `HANDOVER-BUHLO-v0.8.1.md`, каждая запись `PLACED_TEXTURES` удерживает до конца сессии не только RAM-ключ, но и **GPU-копию текстуры (`host texture`, `ID3D12Resource`) в VRAM**! Для 12 ГБ `RTX 4070` на рабочем ПК правильная потокобезопасная сборка мусора `PLACED_TEXTURES` в `v0.8.2` особенно полезна.
4. **Освещение `>4096 px` (`crates/larp-ultrawide/src/patches.rs:1147, 1250`):** условие `let native = o.hosted || ...` включает расширение тайлов освещения для всех `hosted`-выводов шире 4096 px (покрывает `DLAA` и переключение `F10`, хотя при низком внутреннем рендере `DLSS Quality` срабатывает с запасом; юнит-теста на `o.hosted` пока нет).

---

## 4. Техническое задание на релиз `v0.8.2` (собирать на Рабочем ПК)

Ниже перечислены **7 конкретных задач**, выявленных на ревью Claude, которые нужно реализовать, протестировать и выпустить в **`v0.8.2`**:

### Задача 1 (Критично для Intel): Исправить `cpu.rs` (`supports_znver4` / `unavailable_znver4`)
- **Файл:** `launcher/src-tauri/src/cpu.rs` (строки `49–65`, `135–145`)
- **Баг:** сейчас проверяются только 7 флагов AVX-512 (`avx512f`, `bw`, `dq`, `vl`, `vbmi`, `vbmi2`, `vnni`). Однако `-C target-cpu=znver4` генерирует эксклюзивные для AMD инструкции **`sse4a`** (`extrq`/`insertq`), а также `avx512bf16`, `avx512bitalg`, `avx512ifma`, `avx512vpopcntdq`, `gfni`, `vaes`, `vpclmulqdq`. Любой Intel с AVX-512 (Rocket Lake 11-го поколения, Xeon или `12900KF` на раннем BIOS с выключенными E-ядрами) пройдёт текущую проверку, скачает `znver4`-сборку и упадёт с `#UD` (`STATUS_ILLEGAL_INSTRUCTION`).
- **Решение:**
  1. Сверить `rustc --print cfg -C target-cpu=znver4` и добавить в `unavailable_znver4()` полный список расширений над `x86-64-v3` (обязательно включая `"sse4a"`, `"avx512bf16"`, `"avx512bitalg"`, `"avx512ifma"`, `"avx512vpopcntdq"`, `"gfni"`, `"vaes"`, `"vpclmulqdq"`).
  2. В `supports_znver4()` дополнительно проверять вендора CPU (`AuthenticAMD` через `core::arch::x86_64::__cpuid(0)`), чтобы автоапдейтер выбирал `buhlo-7800x3d-rtx5080-win64.zip` строго на совместимых чипах AMD Zen 4+.
  3. Добавить юнит-тест на CPU-профиль «Intel с AVX-512, но без `sse4a`» → обязан выбирать `buhlo-win64.zip`.

### Задача 2: Убрать двойной `prepare_at` и `unsafe { remove_var }` в `mods.rs` / `larp-ultrawide`
- **Файлы:** `apps/larp/src/mods.rs` (`159–199`), `crates/larp-ultrawide/src/lib.rs` (`64–110`)
- **Баги:**
  1. `prepare_at` вызывает `init_options`, который сразу выставляет `VICTORY_RENDER_SCALE` и спавнит поток `ultrawide-window` (`borderless_watcher`), если в `uw-options.ini` включён `borderless`. При фолбэке `if toggled && started.res.is_none() && unlisted.is_some()` `prepare_at` вызывается **второй раз** (оставляя побочные эффекты первого вызова), а в конце `match custom` (`custom == None`) печатает неверный лог про `uw-options.ini`.
  2. `unsafe { std::env::remove_var("LARP_RESOLUTION") }` вызывается *после* потенциального спавна потока `ultrawide-window` и молча затирает выбор разрешения пользователя.
- **Решение:**
  1. Разделить в `larp-ultrawide` чистое чтение/вычисление `Options` (без спавна потоков и `set_env`) и однократную активацию выбранного режима.
  2. Убрать `unsafe { std::env::remove_var("LARP_RESOLUTION") }` — вместо мутации окружения передавать приоритет `ultrawide_target()` явно в инициализацию настроек (`larp_hle::settings` / `apps/larp`) и явно писать в лог/`eprintln!`, когда `LARP_ULTRAWIDE=1` (`uw-options.ini`) переопределяет `LARP_RESOLUTION`.

### Задача 3: Жёсткая проверка `BUHLO-BUILD-ID` у обоих `.exe` в апдейтере
- **Файл:** `launcher/src-tauri/src/updater/install.rs` (`96–105`)
- **Баг:** `if let (Ok(core_stamp), Some(Ok(launcher_stamp))) = ...` молча пропускает проверку, если хотя бы у одного из файлов (`buhlo.exe` или `buhlo-launcher.exe`) нет штампа `BUHLO-BUILD-ID`.
- **Решение:** для всех пакетов с `buhlo.exe` (`core_name.is_some()`, т.е. релизы `>= 0.8.0`) требовать наличия `BUHLO-BUILD-ID` и у `buhlo.exe`, и у `buhlo-launcher.exe` (через `?`, без тихого `if let Ok`), проверяя `core_stamp == launcher_stamp`. Покрыть юнит-тестом пакет с отсутствующим штампом в одном из двух бинарников.

### Задача 4: Fail-fast сверка `SHADER_PACK_SHA256` в `scripts/build-release.ps1`
- **Файлы:** `scripts/build-release.ps1`, `launcher/src-tauri/src/pcsetup.rs`
- **Решение (по рекомендации Claude):** **не** генерировать хеш в `build.rs` (чтобы проверка не стала тавтологией). Вместо этого в `scripts/build-release.ps1` после формирования `$shaderFiles` вычислить итоговый SHA-256 пака по алгоритму из `pcsetup.rs`, распарсить `SHADER_PACK_SHA256` из `launcher/src-tauri/src/pcsetup.rs` и аварийно прерывать сборку релиза (`throw`), если хеши не совпали.

### Задача 5: Безопасная сборка мусора `PLACED_TEXTURES` через `Arc` + `host::retire` (важно для 12 ГБ VRAM RTX 4070!)
- **Файл:** `crates/larp-gpu/src/resource.rs` (`1405`, `3081`, `3261–3268`)
- **Контекст:** в `v0.8.0` удаление из `PLACED_TEXTURES` гонялось с `subrenderWorkers`, потому что читатели копировали сырой `usize`-указатель из-под мьютекса и разыменовывали его без счётчика ссылок. А без удаления каждая размещённая игрой текстура держит свою GPU-копию `ID3D12Resource` до конца сессии.
- **Решение:**
  1. Перевести хранение и кэш `texture_at_cache` с сырых `usize` на `Arc` (читатели клонируют `Arc` под замком / из thread-local кэша).
  2. При освобождении региона памяти удалять записи из `PLACED_TEXTURES`, инвалидировать `texture_at_cache` (через атомарную эпоху/счётчик поколений) и передавать `Arc` в `host::retire`, чтобы `ID3D12Resource` гарантированно доживал до завершения всех записанных и выполняющихся списков команд.

### Задача 6: Профилирование на `i9-12900KF + RTX 4070` и `EcoQoS` для фоновых потоков
- **Файлы:** `crates/larp-hle/src/modules/placement.rs`, фоновые пулы `dstorage` / `pipeline::blobs` / `drivercache`
- **Решение:**
  1. Сначала сделать живой замер на рабочем ПК через оверлей **`F9`** (посмотреть `Limiter`, `busiest thread`, `1% low`, `longest`, `VRAM used / target / budget` на 12 ГБ `RTX 4070`).
  2. Не использовать жёсткие маски `SetThreadAffinityMask`. Для фоновых пулов (`dstorage` распаковка, запись `blobs`, `drivercache`) выставить **EcoQoS** через `SetThreadInformation(..., ThreadPowerThrottling, PROCESS_POWER_THROTTLING_EXECUTION_SPEED)` (на гибридных Intel Windows 11 автоматически уводит их на 8 E-ядер `12900KF`, освобождая 8 P-ядер под игру), а для основных потоков при необходимости использовать мягкий `SetThreadSelectedCpuSets`.

### Задача 7: Тест на `o.hosted > 4096 px` и подсказка по `[picture] frame_rate` vs `[untested] desired_fps`
- Добавить юнит-тест в `crates/larp-ultrawide/src/patches.rs` на расширение тайлов освещения при `o.hosted` и ширине `> 4096` (и по желанию сузить условие так, чтобы при внутреннем рендере `<= 4096` не патчить лишнего, сохранив работу live-переключения в `DLAA` через `F10`).
- Не мигрировать мёртвое поле `desired_fps` (`0x49c`, `settings.rs:1010`) в `frame_rate` (`0x660`), а спрятать `[untested]` в UI или уточнить подсказку лимитера `FPS cap 30`, чтобы она явно указывала на `Frame-rate cap` (`frame_rate`). *(Помнить про Инвариант №3: любая новая UI-строка лаунчера обязана быть переведена во всех 13 файлах `launcher/src/locales/*.ts`!).*

---

## 5. Важная особенность сборки релиза на Рабочем ПК (`i9-12900KF`)

> [!TIP]
> **Рабочий ПК (`Intel i9-12900KF`) МОЖЕТ и ДОЛЖЕН собирать релиз с флагом `-WithZnver4`!**
> В `scripts/build-release.ps1` сборка `buhlo.exe` вызывается с явным `--target x86_64-pc-windows-msvc`, поэтому Cargo применяет `RUSTFLAGS = '-C target-cpu=znver4'` **только к целевому бинарнику `buhlo.exe`**, а `build.rs` и proc-макросы компилируются под хост (`12900KF`) без `znver4` и не падают.
> Благодаря этому один запуск `build-release.ps1 -WithZnver4` на рабочем ПК соберёт **оба** архива (`buhlo-win64.zip` для рабочего ПК и `buhlo-7800x3d-rtx5080-win64.zip` для домашнего ПК), и после публикации релиза `v0.8.2` на GitHub домашний ПК обновится до своего нативного `znver4`-бинарника одной кнопкой прямо из лаунчера!

### Команды проверки и сборки `v0.8.2` на Рабочем ПК

```powershell
git clone https://github.com/zloyBarsuk12/buhlo.git
cd buhlo

# 1. Прогон всех тестов движка и лаунчера
cargo test --workspace --lib
cargo test -p larp --bins
cargo test -p larp --test shader_output
cargo test --manifest-path launcher\src-tauri\Cargo.toml

# Если установлен pnpm (обязательно при правках launcher/src/**):
cd launcher
pnpm install --frozen-lockfile
pnpm test
pnpm run build
cd ..
# (Если launcher/src/** НЕ менялся и pnpm не установлен — распакуйте
#  <ДИСК>:\GTA6\BUHLO\launcher-dist-prebuilt.zip в .\launcher\dist\)

# 2. Бамп версии 0.8.1 -> 0.8.2 синхронно в 5 файлах (Инвариант №4!):
#    - apps/larp/Cargo.toml (+ cargo check для обновления Cargo.lock)
#    - launcher/src-tauri/Cargo.toml (+ cargo check для обновления launcher/src-tauri/Cargo.lock)
#    - launcher/src-tauri/tauri.conf.json
#    - launcher/package.json
#    - CHANGELOG.md (верхний заголовок ## 0.8.2)
#    Закоммитить всё в чистое git-дерево (git status --porcelain пустой!).

# 3. Полная сборка обоих релизных пакетов (указать SSD с >=25 ГБ свободного места):
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-release.ps1 `
    -TargetDir H:\buhlo-build-target `
    -SkipInstaller -WithZnver4

# 4. Публикация релиза v0.8.2 на GitHub (чтобы оба ПК обновлялись из приложения):
git push origin main
gh release create v0.8.2 `
    .\dist\buhlo-win64.zip `
    .\dist\buhlo-7800x3d-rtx5080-win64.zip `
    .\dist\SHA256SUMS.txt `
    -R zloyBarsuk12/buhlo `
    --title "БУХЛО (BUHLO) v0.8.2" `
    --notes "Fixes from v0.8.1 audit: full znver4 CPU detection, single-pass ultrawide init, strict BUILD-ID & SHADER_PACK_SHA256 checks, Arc/retire GC for PLACED_TEXTURES, and Intel Hybrid EcoQoS."
```
