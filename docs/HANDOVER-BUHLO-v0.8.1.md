# HANDOVER: Проект БУХЛО (`BUHLO` v0.8.1) — Инженерный отчёт и контекст для ревью Claude

> [!IMPORTANT]
> Этот документ подготовлен локальным агентом (Antigravity / Gemini) на домашнем ПК пользователя (`PierreDunn`) специально для **Claude** — автора релиза `v0.8.0` и `docs/HANDOVER-BUHLO-v0.8.0.md`. Здесь собраны: полный постмортем реального GPU-краша `v0.8.0` на RTX 5080, точный разбор всех правок релиза `v0.8.1` (коммит `3f0e36fc4236`), живая телеметрия с `49" 5120×1440 (32:9) QD-OLED`, схема двух настроенных ПК (домашнего и переносного рабочего на `H:\GTA6\BUHLO`) и **6 открытых архитектурных вопросов для ревью и планирования `v0.8.2`**.

---

## 1. Паспорт релиза `v0.8.1` и ссылки для проверки

- **Репозиторий:** https://github.com/zloyBarsuk12/buhlo (ветка `main`)
- **Предыдущий базовый тег:** `v0.8.0` (`d3e5d71cd5dc`, `BUHLO-BUILD-ID:d3e5d71cd5dc-20261217205752;`) + хендовер-коммит `a29eaef` (`docs/HANDOVER-BUHLO-v0.8.0.md`)
- **Опубликованный релиз `v0.8.1`:** https://github.com/zloyBarsuk12/buhlo/releases/tag/v0.8.1
  - **Релизный коммит тега `v0.8.1`:** `3f0e36fc423614dd2e665f8724d1ec8e3eee357d`
  - **Дифф `v0.8.0...v0.8.1`:** https://github.com/zloyBarsuk12/buhlo/compare/a29eaef...3f0e36fc4236
  - **Единый `BUHLO-BUILD-ID` во всех бинарниках:** `BUHLO-BUILD-ID:3f0e36fc4236-20261217235105;`
  - **`buhlo-7800x3d-rtx5080-win64.zip`** (`23.56 МБ`, SHA-256: `3d7586314f86b81172626c1738763a8c501dbe58fe432face6fa76b974087d8f`) — `-C target-cpu=znver4`, `lto = "fat"`, `codegen-units = 1` (`BUHLO-CPU:znver4;`).
  - **`buhlo-win64.zip`** (`23.33 МБ`, SHA-256: `7dc13ea0a26cf5c51af595c847ddf85d90be5c536fa18166000c5700d3c7af0a`) — `-C target-cpu=x86-64-v3`, `lto = "fat"`, `codegen-units = 1` (`BUHLO-CPU:x86-64-v3;`).
  - **`SHA256SUMS.txt`** — проверенные контрольные суммы обоих архивов.
- **Статус тестов перед сборкой `v0.8.1`:**
  - `cargo test -p larp-gpu --lib` — **1 493 passed; 0 failed**
  - `cargo test -p larp-ultrawide --lib` — **41 passed; 0 failed**
  - `cargo test -p larp --bins` — **150 passed; 0 failed**
  - `cargo test -p larp --test shader_output` — **3 passed; 0 failed**
  - `cargo test --manifest-path launcher/src-tauri/Cargo.toml` — **348 passed; 0 failed; 7 ignored**
  - Все 4 инварианта из раздела 5 `HANDOVER-BUHLO-v0.8.0.md` (`RUNTIME_ONLY`, `MANAGED_LARP_ENV_KEYS`, 13 локалей, чистое Git-дерево и версионность `0.8.1`) полностью соблюдены.

---

## 2. Постмортем GPU-краша `v0.8.0` и изменения в `larp-gpu`

### Симптом на реальной сессии `v0.8.0`
Через ~20 минут игры на домашнем ПК (`Ryzen 7 7800X3D + RTX 5080`, драйвер `NVIDIA 621.40`, Windows 11 `26300`) произошёл сброс GPU:
- Лаунчер: `GPU failure (0x887A0005). DXGI_ERROR_DEVICE_HUNG (0x887A0006)` (`exitCode: 2289696773`).
- Windows Event Log: `nvlddmkm` Event ID `153` (TDR / GPU fault).
- Лог `larp_gpu::host`: зависание произошло на `submission 404863 (graphics queue, fence 427538)` / `404864`, где исполнялись списки `list 14`, `list 18` (15 compute-шейдеров освещения/трассировки) и `list 24` (35 пайплайнов с `InlineRayTracing` / `RayQuery::Proceed()`), сразу на фоне активного стриминга и компакции BLAS/TLAS.

### Найденные корневые причины и внесённые исправления

#### 1. Главная причина TDR: преждевременное освобождение `rt::HEAP_SLOTS` до истечения 3-кадрового окна `slotfree` (`crates/larp-gpu/src/descriptor.rs`, `rt.rs`)
- **Что было в `v0.8.0`:** для устранения утечки метаданных RT (п. C.8 в `HANDOVER-BUHLO-v0.8.0.md`) в `descriptor.rs::view_slot_freeing` был добавлен немедленный вызов `crate::rt::forget_handle(slot)` в момент освобождения/перезаписи слота на стороне CPU, а в `rt::size_copied` `.get(&slot).copied()` был заменён на одноразовый `.remove(&slot)`.
- **Почему это роняло GPU:** `descriptor::slotfree` специально удерживает физический слот `HostHeap` в карантине **3 полных кадра**, потому что уже отправленные на GPU списки команд (`submission 404863`) всё ещё выполняют `RayQuery::Proceed()` по этому дескриптору TLAS. Однако запись в `rt::HEAP_SLOTS` владеет `Arc<Generation>` (арендой sparse-тайлов памяти TLAS/BLAS). Немедленный `rt::forget_handle(slot)` ронял счётчик ссылок `Arc<Generation>` до нуля на 3 кадра раньше, чем GPU заканчивал обход дерева ускорения → RT-ядро Blackwell читало размапленную виртуальную страницу → `DXGI_ERROR_DEVICE_HUNG (0x887A0006)`.
- **Исправление в `v0.8.1`:**
  - Удалён преждевременный `crate::rt::forget_handle(slot)` из `view_slot_freeing` (`descriptor.rs`); очистка происходит штатно при разрушении/освобождении диапазонов кучи (`forget_heap_range` / `prune_slots_range`) и перезаписи самого слота новым TLAS.
  - В `rt::size_copied` возвращено идемпотентное чтение `.get(&slot).copied()` (на случай повторного чтения `postbuild_info` тайтлом) с адресной очисткой освобождаемых диапазонов через `prune_slots_range`.
- **Полевая проверка:** 25+ минут непрерывной игры в тяжёлых сценах на `RTX 5080`, **`32 825` успешных BLAS compactions**, **0 крашей / 0 TDR**.

#### 2. Откат mid-stream `promote_uav_shadows()` из-за split-brain привязок (`crates/larp-gpu/src/shadow.rs`, `host.rs`)
- **Что было в `v0.8.0`:** `promote_uav_shadows()` (`UAV_PROMOTE_THRESHOLD = 2`, п. B.3) переключал `Shadow`-буфер из CPU-видимого `UPLOAD` в `DEFAULT` VRAM прямо посреди потока сабмитов перед `prepare_copies`.
- **Проблема:** к этому моменту параллельно записанные отложенные `thin` списки команд и живые CBV/SRV/UAV дескрипторы в `HostHeap` уже запекли старый GPU VA `UPLOAD`-ресурса, тогда как последующие барьеры и UAV-диспатчи начинали писать в новый `DEFAULT`-ресурс (split-brain состояния буфера между списками одного кадра).
- **Исправление в `v0.8.1`:** механизм mid-stream `promote_uav_shadows` полностью удалён (`-246` строк в `shadow.rs` и вызов в `host.rs`), возвращена строгая однозначность GPU VA для `Shadow`. *(См. Вопрос №1 в разделе 6 — можно спроектировать безопасную миграцию на границе fence/frame-reset).*

#### 3. Восстановление append-only инварианта `PLACED_TEXTURES` (`crates/larp-gpu/src/resource.rs`, `texevents.rs`)
- **Что было в `v0.8.0`:** физическое удаление записей из реестра `PLACED_TEXTURES` при освобождении региона `XMem` (п. C.7).
- **Проблема:** `PLACED_TEXTURES` содержит только легковесные метаданные-оболочки (не сами D3D12-ресурсы, которые освобождаются штатно), а потоки записи `subrenderWorkers` (6–8 потоков) конкурентно резолвят `texture_at` по адресам `XMem` параллельно с потоком сабмита. Немедленное удаление и переиспользование индекса/диапазона между потоками создавало окно гонки при быстром переразмещении пулов текстур.
- **Исправление в `v0.8.1`:** возвращена append-only семантика оболочек на время жизни процесса (расход RAM пренебрежимо мал, гонки исключены).

#### 4. Разделение `D3D12_HEAP_TYPE_UPLOAD` для Copy-Queue staging и `GPU_UPLOAD` (ReBAR) для шейдеров (`crates/larp-gpu/src/staging.rs`, `host.rs`, `vendor.rs`)
- **Что изменилось:** промежуточные арены `staging.rs` (источники для `CopyBufferRegion` / Copy Queue) оставлены в системной памяти `D3D12_HEAP_TYPE_UPLOAD`, тогда как прямой ReBAR `D3D12_HEAP_TYPE_GPU_UPLOAD` сохранён для буферов прямого чтения GPU. На 16 ГБ RTX 5080 в `5120×1440` это экономит сотни мегабайт дефицитного локального DXGI-бюджета и позволяет Copy-движку тянуть DMA по PCIe 5.0 x16 напрямую из ОЗУ в GDDR7.
- **Архитектурная чистка `vendor.rs`:** прямая проверка `GpuFamily::NvidiaBlackwell` перенесена из `host.rs` в поле `gpu_upload_relaxed_headroom` структуры `HostPolicy` в `crates/larp-gpu/src/vendor.rs`, благодаря чему снова зелёный контрактный тест `vendor::tests::only_vendor_module_selects_host_policy`.

---

## 3. Исправления Super-Ultrawide `32:9` (`5120×1440`) и тайлов освещения `>4096 px`

При проверке на реальном мониторе пользователя выяснилось, что дома установлен **не 21:9 (`3440×1440`), а 49″ 32:9 MSI QD-OLED `5120×1440`** (`MSI4FA8`, HDR True Black 400: `max_nits = 436.096`, `max_full_nits = 240.0`). Всплыли две проблемы:

1. **Приоритет `LARP_ULTRAWIDE=1` над 21:9 пресетом `LARP_RESOLUTION` (`apps/larp/src/mods.rs`):**
   - Когда в конфиге одновременно стояли `ultrawide: true` (`LARP_ULTRAWIDE=1`) и `resolution: "3440x1440"` (`LARP_RESOLUTION=3440x1440`), `mods.rs` выбирал ветку `unlisted_output` для `3440×1440` вместо автоопределения монитора (`uw-options.ini` `auto_res = true`), из-за чего игра запускалась в 21:9 с чёрными полосами по краям 32:9 экрана.
   - **Исправление:** при `LARP_ULTRAWIDE=1` и `auto_res = true` нативный патчер `larp-ultrawide` получает приоритет над 21:9/16:10 пресетами и разворачивает игру на полные `5120×1440`.
2. **Расширение тайловых списков освещения `>4096 px` в режиме `DLAA` (`crates/larp-ultrawide/src/patches.rs`):**
   - 8-битные координаты тайлов освещения переполняются при ширине `> 4096 px` (правая часть экрана `4096..5120` остаётся без света или с артефактами). Функция `tile_lists_need_widening` проверяла внутреннее разрешение до апскейла, но упускала случай `o.hosted` вывода `> 4096 px` (актуально для `DLAA / native` `5120×1440 → 5120×1440` и при переключении режима DLSS на лету через `F10`).
   - **Исправление:** `tile_lists_need_widening` теперь включает 30-битное расширение тайлов всегда, когда `o.hosted` ширина вывода превышает `4096 px`.

---

## 4. CPU-Aware автообновлятор в лаунчере и сборка релиза

В `v0.8.0` встроенный апдейтер всегда качал только `ASSET_NAME = "buhlo-win64.zip"` (`x86-64-v3`), то есть при обновлении из приложения на `7800X3D` перезаписывал бы специализированный `znver4` бинарник универсальным. Кроме того, на домашнем ПК в разделе «Система» горело предупреждение `Замены шейдеров: Требуется исправление` из-за устаревшего `SHADER_PACK_SHA256`.

### Что сделано в `v0.8.1`:
1. **`launcher/src-tauri/src/cpu.rs`:** добавлены `supports_znver4() -> bool` (детектор полного набора `AVX-512` для `znver4`) и `incompatibility_bytes(&[u8])` (проверка маркера `BUHLO-CPU:...;` прямо по байтам скачанного `buhlo.exe` в памяти до замены файлов на диске).
2. **`launcher/src-tauri/src/updater.rs` & `updater/history.rs`:**
   - Добавлена константа `ZNVER4_ASSET_NAME = "buhlo-7800x3d-rtx5080-win64.zip"` и поле `asset_name: String` в `UpdateInfo`.
   - `info_for_cpu` автоматически выбирает `buhlo-7800x3d-rtx5080-win64.zip` на системах с `supports_znver4() == true` (с прозрачным откатом на `buhlo-win64.zip`, если в конкретном релизе выложен только один архив) и `buhlo-win64.zip` на Intel / без AVX-512 (включая рабочий ПК `i9-12900KF`).
   - `download_verified_zip` сверяет выбранный `asset_name` по `SHA256SUMS.txt`.
   - `allowed_release_entry` и `shader_inventory` корректно принимают как плоские архивы, так и архивы с корневой папкой `buhlo-win64/` или `buhlo-7800x3d-rtx5080-win64/`.
3. **`launcher/src-tauri/src/updater/install.rs`:**
   - Перед распаковкой проверяются `cpu::incompatibility_bytes` и строгое равенство `BUHLO-BUILD-ID` между новым `buhlo.exe` и новым `buhlo-launcher.exe`.
   - В `Journal::save` добавлен превентивный вызов `super::cleanup_backup(&path)` перед проверкой отсутствия `.old`, чтобы оставшийся от прошлого запуска `buhlo-launcher.exe.old` никогда не блокировал следующее обновление.
4. **`launcher/src-tauri/src/pcsetup.rs`:** `SHADER_PACK_SHA256` обновлён на актуальный хеш всех 183 файлов текущего пака (`8e5edc986798664a9b18545ea18a69f20220bcdd01c46205810b3bedef719dca`).
5. **`scripts/build-release.ps1`:** добавлен безопасный fallback — если `pnpm` и `corepack` отсутствуют в `PATH`, но `launcher\dist\index.html` уже собран, скрипт использует готовый фронтенд-бандл вместо аварийного выхода.

---

## 5. Телеметрия производительности и текущая конфигурация двух ПК

### Эволюция FPS на домашнем ПК (`7800X3D + RTX 5080`, `5120×1440` 32:9)

| Этап настройки | Разрешение рендера → Вывод | Базовый / FG FPS | `1% low` / `longest` | VRAM Used / Budget | Главный узкий узел (`F9 Limiter`) |
|---|---|---|---|---|---|
| 1. Старт (`DLAA Native` + `RR On` + `FG 3x`, кэш на переполненном `C:`) | `5120×1440 → 5120×1440` | `22–26` (`67`) FPS | `10–13 FPS` / **`327 ms`** | `13.2 / 14.1 GB` | `GPU 88–93% busy` + давление VRAM + статтеры `RR` на 7.37 Мп |
| 2. Снижение рендера, но без `frame_rate = 60` (`desired_fps = 60` не снимает кап!) | `2976×832 → 5120×1440` | `30` (`90`) FPS | `25 FPS` / `63.6 ms` | `12.0 / 13.8 GB` | **`FPS cap 30`** (тайтл читает `[picture] frame_rate`, а не `[untested] desired_fps`) |
| 3. `DLSS Quality` + `RR On` + `FG 4x` + `frame_rate = 60` | `3408×960 → 5120×1440` | `28` (`112`) FPS | `15 FPS` / `95.0 ms` | `12.3 / 13.5 GB` | `GPU 99% busy` (`nvngx_dlssd` Ray Reconstruction съедает весь запас кадра) |
| 4. **Финал (`DLSS Quality` + `RR Off` + `FG 4x` + `subrenderWorkers = 6` + плотность 65–75% + кэш на NVMe `F:`)** | `3408×960` / `2976×832 → 5120×1440` | **`29–34` (`118–137+`) FPS** | **`19–21 FPS` / `52.7 ms`** | **`11.1–11.5 / 13.6 GB`** | Ровный фреймтайм, запас `~2.2 ГБ` VRAM, `0` предупреждений ПК |

### Сводка по обоим компьютерам пользователя

#### ПК №1 — Домашний (`Ryzen 7 7800X3D + RTX 5080 16 GB + 49" 5120×1440 QD-OLED`)
- **Лаунчер и движок (`znver4`):** `C:\Users\PierreDunn\Desktop\buhlo\`
- **Игра:** `F:\GTA6\Game`
- **Сейвы и кэш (`22.3 ГБ` перенесены с `C:` на NVMe `F:`, на `C:` освобождено `+32 ГБ` → `45.4 ГБ` свободно):** `F:\BUHLO\data` и `F:\BUHLO\cache`
- **Ключевые параметры (`HOME PC`):**
  - `launch`: `console = "series-x"`, `resolution = "default"`, `ultrawide = true`, `subrenderWorkers = 6` (оставляет 2 физических ядра Zen 4 под главный поток симуляции без SMT-конкуренции), `keptMipsMb = 1024`, `mipBias = -0.4`, `prepareMode = "balanced"`, `rainFix = true`, `allowTearing = true`, `vsync = false`, `asyncCompute = true`.
  - `settings.ini`: `hdr = on`, `hdr_peak_brightness = 500` (под реальный пик `436 нит` True Black 400), `hdr_black_level = 40`, `hdr_paper_white = 120`, `frame_rate = 60`, `upscaler = dlss`, `upscaler_mode = quality`, `upscaler_sharpening = 0.4`, `upscaler_sharpener = rcas`, `ray_reconstruction = off`, `frame_generation = 4x`, `reflex = boost`, `draw_scale = 70%`, `crowd_density = 65%`, `traffic_density = 75%`, `depth_of_field = off`, `motion_blur = off`, `vignette = off`, `aim_vignette = off`.

#### ПК №2 — Рабочий (`Intel Core i9-12900KF + RTX 4070 12 GB + 32" 3840×2160 4K OLED`)
- **Формат:** полностью автономная портативная сборка на переносном диске `H:\GTA6\BUHLO\` рядом с `H:\GTA6\Game` (активирована через `buhlo-portable.txt` + автоскрипт `Run-Work-PC.cmd`, автоматически подставляющий букву диска при смене тома в Windows).
- **Движок (`x86-64-v3`):** `H:\GTA6\BUHLO\buhlo.exe` + все проверенные рантаймы (`D3D12`, `SDL3.dll`, `dlss`, `dlss-int8`, `dlss-nr-compat`, `streamline`, `mfg`, `ultrawide`) + все сохранения в `H:\GTA6\BUHLO\data`.
- **Предкомпилированный портативный кэш шейдеров (`~4.3 ГБ`):** в `H:\GTA6\BUHLO\cache\` перенесены все GPU-независимые DXIL-переводы (`cache\shaders\00..ff`) и манифесты прогрева (`created-shaders.bin`, `created-pipelines.bin`, `drawn-pipelines.txt`, `quad-pipelines.txt`), **но намеренно исключена** папка `pipelines\blobs\` (драйверные PSO от RTX 5080, которые RTX 4070 всё равно отклонил бы с `D3D12_ERROR_ADAPTER_NOT_FOUND`). На рабочем ПК RTX 4070 пропустит стадию трансляции шейдеров DXBC→DXIL и сразу соберёт чистые Ada PSO.
- **Ключевые параметры (`WORK PC (12900KF + RTX 4070 OLED)`):**
  - `3840x2160`, `ultrawide = false`, `DLSS Performance` (`1920×1080 → 3840×2160`) + `RCAS 0.3`, `DLSS FG 2x` (нативный Ada Optical Flow без `MFGUnlocker`), `frame_rate = 60`, `ray_reconstruction = off` (экономит ~700–900 МБ из 12 ГБ VRAM), `keptMipsMb = 512`, `mipBias = -0.35`, `draw_scale = 80%`, `crowd_density = 75%`, `traffic_density = 85%`, `hdr = on` (`black_level = 40`, `paper_white = 120`).

---

## 6. Темы и вопросы для архитектурного ревью Claude (идеи на `v0.8.2`)

Клод, посмотри, пожалуйста, свежим взглядом на коммит `3f0e36fc4236` и телеметрию выше. Особенно интересно твоё мнение по следующим 6 пунктам:

1. **Безопасный редизайн `UAV Shadow Promotion` (`shadow.rs`):**
   - Мы полностью убрали `promote_uav_shadows()`, чтобы исключить split-brain между уже записанными `thin` списками / `HostHeap` и новым `DEFAULT`-буфером. Если возвращать эту оптимизацию в `v0.8.2`, какой путь чище:
     - *(а)* выполнять промоушен строго в точке, где нет ни одного открытого/записанного `thin` списка и все слоты `HostHeap`, ссылающиеся на `Shadow`, атомарно переписываются на новый GPU VA с `CopyBufferRegion` инициализацией;
     - *(б)* или вообще выделять такие буферы изначально в `GPU_UPLOAD` (ReBAR) при рождении, если известны флаги `ALLOW_UNORDERED_ACCESS`, без смены `ID3D12Resource` на лету?
2. **Пиннинг потоков под гибридный `i9-12900KF` (8 P-cores + 8 E-cores) и `busiest thread = 88%` на `7800X3D`:**
   - Когда на `5120×1440` мы сняли упор в GPU (`GPU 78–83%`), оверлей `F9` показал `Limiter: CPU`, `busiest thread: 88%`. Снижение `subrenderWorkers` с `8 (Auto)` до `6` на 8-ядерном `7800X3D` ощутимо сгладило фреймтайм.
   - На рабочем **`i9-12900KF`** (8 P-ядер / 16 потоков + 8 E-ядер = 24 логических потока) `subrenderWorkers = 0 (Auto)` и фоновые пулы (`dstorage` 12 потоков, `blobs` writer, `drivercache`) могут уводить нити тайтла на медленные E-ядра или наоборот сажать фоновую распаковку на P-ядра главного потока. Стоит ли в `crates/larp-hle/src/modules/placement.rs` добавить распознавание Intel Hybrid (`EfficiencyClass` через `GetLogicalProcessorInformationEx`) — закрепляя главный поток и `subrenderWorkers` строго на P-ядрах, а `dstorage` / `blobs` / `async_close` — на E-ядрах?
3. **Epoch-GC для `PLACED_TEXTURES` (`resource.rs`):**
   - Сейчас `PLACED_TEXTURES` снова append-only на время сессии ради 100% потокобезопасности с `subrenderWorkers`. Достаточно ли этого навсегда (учитывая копеечный размер структуры оболочки), или для многочасовых марафонов лучше привязать удаление старых оболочек к тому же 3-кадровому/fence-карантину, что и `descriptor::slotfree`?
4. **Аномальная тяжесть `DLSS Ray Reconstruction` на `5120×1440` (7.37 Мп):**
   - На скриншотах `F9` включение `ray_reconstruction = on` на `5120×1440` даже в `DLSS Quality` (`3408×960 → 5120×1440`) упирает RTX 5080 в `GPU 99% busy` (`28` базовых FPS вместо `34+`) и даёт спайки `longest` до `95–200+ ms`, хотя в оверлее буферы `ray reconstruction` занимают всего `68–202 MB`. Нет ли в `crates/larp-gpu/src/dlss/` лишнего синхронного барьера или неоптимального пресета RR для сверхшироких (`32:9`) таргетов?
5. **Автогенерация `SHADER_PACK_SHA256` в `launcher/src-tauri/build.rs`:**
   - Сейчас `SHADER_PACK_SHA256` прописан константой в `launcher/src-tauri/src/pcsetup.rs`. Любая правка `.hlsl` или смена версии Windows SDK `dxc.exe` меняет байты `.dxil` и зажигает жёлтый варнинг в лаунчере, пока константу не обновят руками. Имеет ли смысл вычислять SHA-256 дерева `target/shader-replace` автоматически в `build.rs` при релизной сборке (с fallback-константой для `cargo test` без собранных шейдеров)?
6. **Путаница между `[picture] frame_rate` и `[untested] desired_fps`:**
   - В старом конфиге пользователя было сохранено `desired_fps = 60`, но `frame_rate` оставался дефолтным (`30`), из-за чего игра упиралась в `Limiter: FPS cap 30`, хотя пользователь думал, что лимит `60` уже выставлен. Стоит ли вообще убрать мёртвый `desired_fps` из `settings.rs` (или автоматически мигрировать `desired_fps -> frame_rate` при загрузке `settings.ini`)?
