# HANDOVER: Проект БУХЛО (`BUHLO` v0.8.0) — Контекст для локального агента на домашнем ПК

> [!IMPORTANT]
> Этот документ предназначен для локального ИИ-ассистента (Gemini / Antigravity) на домашнем ПК пользователя (`PierreDunn`). Он содержит полную карту архитектуры, локальных путей, аппаратных оптимизаций под **AMD Ryzen 7 7800X3D + NVIDIA GeForce RTX 5080**, всех внесённых исправлений над upstream `skuza-oss/vodka v0.7.7` и строгих инвариантов сборки/тестирования.

---

## 1. Паспорт проекта и релизов

- **Название форка:** **БУХЛО** (`BUHLO`, бинарники `buhlo.exe` и `buhlo-launcher.exe`, Tauri ID `io.github.zloybarsuk12.buhlo`)
- **Лицензия:** `GPL-3.0-or-later` (публичный репозиторий с полным исходным кодом и сохранением уведомлений `LICENSE` и `licenses/*`)
- **Базовый upstream:** `https://github.com/skuza-oss/vodka` (`v0.7.7`, коммит `6a4f304`)
- **Боевой GitHub-репозиторий:** https://github.com/zloyBarsuk12/buhlo (ветка `main`)
- **Опубликованный релиз `v0.8.0`:** https://github.com/zloyBarsuk12/buhlo/releases/tag/v0.8.0
  - Релизный коммит тега `v0.8.0`: `d3e5d71cd5dc` (`BUHLO-BUILD-ID:d3e5d71cd5dc-20261217205752;`)
  - **`buhlo-7800x3d-rtx5080-win64.zip`** (`22.48 МБ`, SHA-256: `1b82950c46b57fd453c8575938b9f2905485c991b411a6e8b79f3452842b9f85`) — **основной пакет для этого ПК**, скомпилированный с `-C target-cpu=znver4`, `lto = "fat"`, `codegen-units = 1` (маркер `BUHLO-CPU:znver4;`).
  - **`buhlo-win64.zip`** (`22.26 МБ`, SHA-256: `6c69e6c54136ee79aecc05e729f9ef5e52a5aae9719b3d23e7ab1a43da53d725`) — универсальный пакет (`-C target-cpu=x86-64-v3`, маркер `BUHLO-CPU:x86-64-v3;`), используемый также встроенным модулем самообновления лаунчера (`ASSET_NAME = "buhlo-win64.zip"`).

---

## 2. Домашний ПК пользователя (`PierreDunn`) — Железо, пути и конфигурация

### Аппаратная платформа
| Компонент | Спецификация | Особенности для движка `buhlo.exe` |
|---|---|---|
| **CPU** | **AMD Ryzen 7 7800X3D** | Архитектура **Zen 4 (`znver4`)**, 1 CCD (8 ядер / 16 потоков без межчиплетных задержек), **96 МБ 3D V-Cache** (`L3 = 98304 КиБ`), полный 512-битный **AVX-512** (`avx512f`, `avx512bw`, `avx512dq`, `avx512vl`, `avx512vbmi`, `avx512vbmi2`, `avx512vnni`) без сброса частот. |
| **GPU** | **NVIDIA GeForce RTX 5080** | Архитектура **Blackwell (GB203)**, **16 ГБ GDDR7** (DXGI бюджет ~14.08 ГБ), **PCIe 5.0 x16 Resizable BAR** (`D3D12_HEAP_TYPE_GPU_UPLOAD`), нативный **DLSS 4 Multi Frame Generation (`2× / 3× / 4×`)** + Transformer SR/RR + подписанный `nvngx_dlssnr.dll`. |
| **Экран** | **`3440×1440` (21:9 Ultrawide)** | Автоматически активирует встроенный синхронный патчер `larp-ultrawide` (`prepare_at` + `apply_to_image`). |

### Локальные пути на домашнем ПК (`PierreDunn`)
- **Папка установленного БУХЛО:** `C:\Users\PierreDunn\Desktop\buhlo\`
  - Ядро (`larpExe`): `C:\Users\PierreDunn\Desktop\buhlo\buhlo.exe`
  - Лаунчер: `C:\Users\PierreDunn\Desktop\buhlo\buhlo-launcher.exe`
  - Шейдеры замены: `C:\Users\PierreDunn\Desktop\buhlo\shader-replace\` (включая `nvidia-od\191ecaed66eea3b1.compute.dxil`)
  - Рантаймы рядом с `buhlo.exe`: `D3D12\`, `dlss\`, `streamline\`, `fsr\`, `SDL3.dll`
- **Папка игры (`gameDir`):** `F:\GTA6\Game` (`game_scarlett_master.exe`)
- **Каталог данных и сохранений (`dataDir`):** `C:\Users\PierreDunn\AppData\Roaming\app.skuza.vodka\data` *(общий с предыдущей установкой для сохранения всех сейвов и `settings.ini`)*
- **Папка кэша шейдеров и PSO (`cacheDir`):** `C:\Users\PierreDunn\AppData\Roaming\app.skuza.vodka\cache` *(общая со старым кэшем v0.7.7 — полная совместимость блобов `blobs-*` и `shaders-cache`)*
- **Конфиг и логи самого лаунчера БУХЛО:**
  - `C:\Users\PierreDunn\AppData\Roaming\io.github.zloybarsuk12.buhlo\launcher-config.json`
  - `C:\Users\PierreDunn\AppData\Roaming\io.github.zloybarsuk12.buhlo\logs\launcher.log`
  - *(Если рядом с `buhlo-launcher.exe` создать `buhlo-portable.txt`, конфиг и логи перейдут в `C:\Users\PierreDunn\Desktop\buhlo\`)*

### Боевые настройки графики и запуска на этом ПК
- **Профиль консоли:** `Series X`
- **Разрешение:** `3440×1440`
- **Апскейлер:** `DLSS` → **`Исходное разрешение / DLAA · 3440×1440`** (или `Качество` для ещё более высокого базового FPS) + **DLSS Ray Reconstruction: `Вкл`**
- **Генерация кадров:** Генератор `DLSS`, режим `2×` / `3×` (для 144–175 Гц) или `4×` (для 240 Гц)
- **Разблокировка генерации кадров (`useMfgUnlocker`):** **`Выкл`** *(на RTX 5080 MFG 2×–4× работает нативно через официальный NVIDIA Streamline; `MFGUnlocker.dll` нужен только для RTX 20/30/40 и меняет ключ `warm-manifest`)*
- **NVIDIA Reflex:** `Вкл` (или `Усиление`)
- **Потоки записи рендера (`subrenderWorkers`) и бюджеты памяти:** `Авто (0 / пусто)` — движок сам поднимает все **8** потоков записи, кэш под 3D V-Cache и прямой ReBAR `GPU_UPLOAD`.

---

## 3. Архитектура кодовой базы

```mermaid
flowchart LR
  UI["launcher/src (TypeScript + Vite SPA)"] --> Tauri["launcher/src-tauri (Rust Tauri v2)"]
  Tauri -->|spawns & monitors| App["apps/larp (bin: buhlo.exe)"]
  App --> UW["crates/larp-ultrawide (VI-Ultrawide sync patcher)"]
  App --> Loader["crates/larp-loader & larp-pe (Xbox PE mapper + detours)"]
  App --> Game["crates/larp-game (title hooks, subrender tables, settings)"]
  App --> HLE["crates/larp-hle (Xbox OS/GDK, XMem, DirectStorage, APU/DSP)"]
  HLE --> GPU["crates/larp-gpu (D3D12 translator, VRAM/ReBAR, RT, DLSS/Streamline)"]
  GPU --> Shader["crates/larp-shader (DXBC/GFX10 -> DXIL SM 6.6 translator)"]
  HLE --> Formats["crates/larp-formats (XMA2 AVX-512/AVX2, BCPack) + larp-deflate + larp-opus"]
```

- **Два отдельных Cargo workspace:**
  1. Корневой `Cargo.toml` (`crates/*` + `apps/larp`, собирает `buhlo.exe`).
  2. `launcher/src-tauri/Cargo.toml` (независимый `[workspace]`, собирает `larp-launcher.exe`, который упаковывается как `buhlo-launcher.exe`).

---

## 4. Полный реестр изменений БУХЛО v0.8.0 относительно `vodka v0.7.7`

### A. Аппаратные оптимизации под Ryzen 7 7800X3D (`znver4`) и RTX 5080 (`Blackwell`)
1. **PCIe 5.0 x16 ReBAR `D3D12_HEAP_TYPE_GPU_UPLOAD` для 16 ГБ Blackwell (`crates/larp-gpu/src/host.rs`, `staging.rs`):**
   - Динамические upload/feed-арены используют прямое отображение в GDDR7 (`D3D12_HEAP_TYPE_GPU_UPLOAD`) с автоматическим откатом на `D3D12_HEAP_TYPE_UPLOAD`.
   - `gpu_upload_policy` учитывает общий DXGI-бюджет карты (`>= 13 GiB`) и семейство `GpuFamily::NvidiaBlackwell`, удерживая прямой ReBAR активным вплоть до защитного резерва **`2.5 GiB`** свободной VRAM (вместо порога `12 GiB` свободной памяти, который отключал бы ReBAR на 16 ГБ карте сразу после загрузки меню). Управляется `LARP_GPU_UPLOAD` (`auto` / `1` / `0`).
2. **512-битный `AVX-512BW` диффинг теневых буферов (`crates/larp-gpu/src/shadow.rs`):**
   - `first_difference`, `last_difference` и `changed_runs` используют runtime-диспетчеризацию `#[target_feature(enable = "avx512f,avx512bw")]` (`_mm512_cmpeq_epi8_mask`, 64 байта за инструкцию в `zmm` прямо из 96 МБ 3D V-Cache) с откатом на `AVX2` (32 байта) и скалярный хвост.
3. **512-битный `AVX-512F` + `AVX2+FMA` декодер аудио XMA2 (`crates/larp-formats/src/xma.rs`):**
   - Внедрён 4-канальный `f64` `imdct_avx2` + 8-канальный `f64` (`__m512d`) `fft_avx512` и 16-канальный `f32` (`__m512`) `window_avx512` с побитовой IEEE-754 идентичностью скалярному эталону (`LARP_XMA_SIMD=0` отключает).
4. **Детектор AMD 3D V-Cache (`crates/larp-hle/src/modules/placement.rs`, `dstorage/inflate_cache.rs`):**
   - `largest_l3_cache_bytes()` и `has_3d_vcache()` определяют домены `L3 >= 64 MiB` (у 7800X3D `96 MiB`) и автоматически увеличивают рабочий RAM-кэш распакованных блоков DirectStorage (`inflate_cache`) на `+256 МБ` (`512 -> 768 МБ` на 32 ГБ ОЗУ, `768 -> 1024 МБ` на 48+ ГБ ОЗУ).
5. **Полная `/O2` оптимизация C/C++ ядер (`crates/larp-deflate/build.rs`, `crates/larp-gpu/build.rs`) и `znver4` сборка (`scripts/build-release.ps1`, `apps/larp/src/main.rs`, `launcher/src-tauri/src/cpu.rs`):**
   - `libdeflate 1.27` (включая `adler32_x86_avx512_vl512_vnni` и `deflate_decompress_bmi2`) и `D3D12MemAlloc.cpp` переведены на `.opt_level(3)` (`/O2`).
   - Флаг `-WithZnver4` в `scripts/build-release.ps1` собирает нативный `znver4` бинарник (`BUHLO-CPU:znver4;`), а `cpu.rs` проверяет поддержку `AVX-512` перед стартом, защищая старые CPU от `#UD`.

### B. Общие модернизации производительности движка
1. **`watch.rs` — Плоский `SUB_JOURNALS` и Hot-Block VEH Cooldown:** `BTreeMap` заменён на плоский `Vec<SubEntry>` с атомарной битовой маской быстрого пропуска; 64 КБ блоки с `3+` подряд кадрами исключений VEH получают 8-кадровый cooldown без пинг-понга `VirtualProtect(PAGE_READONLY)` + TLB shootdown (`LARP_WATCH_HOT_BYPASS`, по умолчанию включён).
2. **`host.rs` — Асинхронный `CommandList::Close()` по умолчанию:** фоновый воркер закрытия списков команд включён по умолчанию (`LARP_ASYNC_CLOSE` on, если не `0`), убирая кодирование команд драйвером с нити сабмита.
3. **`shadow.rs` — Раннее продвижение UAV-буферов в VRAM:** порог `UAV_PROMOTE_THRESHOLD` снижен до `2` чистых GPU-записей без грязных CPU-страниц (`promote_uav_shadows()`), избавляя от синхронных `take_snapshots()`.
4. **`detile_gpu.rs` & `mips.rs` — Расширенный GPU Compute Detiling:** включён быстрый GPU-детайлинг для `loaded_detile`, `level > 0`, 2D-массивов/кубмап и `1x1` не-XOR тайловых форматов 4/8/16 байт.

### C. Все 9 устранённых утечек RAM и VRAM
1. **`drivercache.rs` (+1..3.5 ГБ RAM):** `uncached_pipeline_created()` вызывает `request_retrim(...)` при компиляции PSO во время игры; воркер повторно чистит уже известные адаптеры `done[..earlier]`, а `Schedule::keep_waiting` удерживает `Self::Automatic`.
2. **`ownedslab.rs` (утечка 16 МБ WDDM-куч):** `shared` (`WRITE_BACK + L0`) переведён на пул переиспользования `SHARED_REUSE: ReuseSlabs<ID3D12Heap>` с `SlotTag` COM-освобождением, обнулением при выдаче и `ownedslab::sweep()`.
3. **`descriptor.rs` & `texevents.rs` (`REGISTRY.written`):** `slot_writing` вызывается только при `in_shader_heap == true`, а при удалении кучи вызывается `texevents::forget_heap_range(base, end)`.
4. **`draw.rs` & `dstorage/inflate_cache.rs`:** в `draw::State::clear()` голые `.clear()` заменены на `.reuse()` (сжатие буферов `> 16 КиБ`, включая `FlatBundleCache`); в `inflate_cache.rs` добавлена проверка свободной физической памяти (`GlobalMemoryStatusEx` с 500 мс атомарным кэшем): при `< 2.5 GiB` свободной RAM блоки из дискового стора не дублируются в RAM, а шарды поджимаются к 25% лимита.
5. **`pipeline/make.rs` & `pipeline.rs` (+100..400 МБ DXIL):** счётчик `UNSHED_DXIL_BYTES` вызывает `shed_dxil()` при накоплении `>= 8 МиБ` даже на малых пачках (`peak < 10`), включая `UNPROMOTED`.
6. **`pipeline/{make.rs, created.rs, host.rs}` (+300..800 МБ PSO метаданных):** `BuiltPipeline::state` скрыт под `#[cfg(feature = "diagnostics")]`, убрано вечное кэширование `GraphicsState::described`, ротация `drawn-pipelines.txt` ограничена `32 768` записями.
7. **`resource.rs` & `texevents.rs`:** освобождённые текстуры удаляются из `PLACED_TEXTURES` (с инвалидацией `texture_at_cache`) и `texevents::Objects::filled`.
8. **`rt.rs`:** добавлены `rt::forget_handle` / `rt::forget_heap_range` для `HEAP_SLOTS.by_handle` и очистка `rt::SLOTS` при освобождении регионов.
9. **`allocators.rs` & `host.rs`:** включена ротация `ID3D12CommandAllocator` каждые `600` сбросов на Windows (переопределяется `LARP_ALLOCATOR_RESETS`), а при завершении `SMALL_LISTS` и `SMALL_COMPUTE_LISTS` сразу дренируется `held: Vec<Arc<Shadow>>`.

### D. Все 22 исправленных бага стабильности, безопасности и лаунчера
1. **COM-пиннинг `Resource` (`descriptor/stage.rs`, `descriptor.rs`, `descriptor/host.rs`, `resource.rs`):** `view_at` удерживает живой `Resource` через `object::add_ref_alive` под `VIEWS.lock()` и возвращает RAII-гард `PinnedView` (закрыт UAF на `EntryTurn::Busy` и `HostHeap`).
2. **COM-пиннинг `Heap` (`descriptor.rs`):** `descriptor::release` использует `object::release_boxed_held` под `SHADER_HEAPS.ranges.write()`, а `shader_slot` / `BatchHeap::resolve` возвращают `PinnedHeap` (закрыт UAF `Box<Heap>`).
3. **Защита от `STATUS_GUARD_PAGE_VIOLATION` (`watch.rs`):** добавлен `verified_views: PageBits` (только блоки с успешным `VirtualProtect`), `read_only_why` возвращает `4` строго для `protected | verified_views`, ужесточён `is_view`.
4. **Синхронный `larp-ultrawide` без гонки потоков (`crates/larp-ultrawide`, `apps/larp/src/{mods.rs, run.rs}`):** убран фоновый поллинг-поток `Sleep(1)` с гонкой `VirtualProtect` по живому `.text`; добавлены `prepare_at` и синхронный `apply_to_image(image.base())` сразу после `larp_loader::load` до установки хуков.
5. **Сборка с Cargo 1.100+ и поиск Windows SDK DXC (`apps/larp/build.rs`, `Cargo.toml`, `rust-toolchain.toml`):** поиск предка `build` по имени папки (исправлен провал теста `shader_output`), численная сортировка версий Windows Kits для `dxc.exe`, `rust-toolchain = "stable"`, `rust-version = "1.89"`, замена устаревших `Atomic::fetch_update` на `try_update`.
6. **Чтение потока пайплайна без UB выравнивания (`crates/larp-ultrawide/src/tiles.rs`):** `tiles::stream` переписан на побайтовый буфер с `read_unaligned`/`write_unaligned` и сохранением полного `size` (без усечения хвостовых 4 байт).
7. **Сохранение оригинальных хешей шейдеров >4096px (`larp-ultrawide/src/tiles.rs`, `larp-gpu/src/pipeline.rs`, `apps/larp/src/mods.rs`):** `thread_local!` стек `original_for_widened` связан с `larp_gpu::register_widened_shader_lookup`, сохраняя правила `by_hash` и корректно пропуская 8-битный `191ecaed66eea3b1.compute.dxil` при активном 30-битном расширении тайлов.
8. **Защита `shader_replace` при `LARP_UNCAPPED_VIEWS` (`shader_replace.rs`):** `Replacements::active()` требует `view_heap_limit() == 999_999 && heap_view_slot() == 606_783` для всех шейдеров замены.
9. **Защита `larp-opus` от `#UD` без AVX в ОС (`crates/larp-opus/build.rs`):** `cpu_probe.c` (`OSXSAVE` + `XCR0`) компилируется на всех `x86_64` сборках (debug/release, MSVC/GNU).
10. **Барьер `SeqCst` в звуковом движке (`crates/larp-hle/src/modules/apu.rs`):** закрыта Dekker Store–Load гонка потери пробуждения между `slot.done` и `shared.owed`.
11. **Сохранность контейнера `Player` при импорте сейвов (`launcher/src-tauri/src/save_import.rs`):** выборочный импорт слотов сохраняет не-`SARC` папки активного профиля (`Player`), чистит пустые конфликтующие `SARC*` в `staged` (исправлен `AlreadyExists`, баг #19) и сопоставляет профили регистронезависимо на Windows NTFS.
12. **Проверка сертификата AMD FSR (`scripts/get-runtimes.ps1`):** переход на `X509NameType::SimpleName` для корректного приёма сертификата `"Advanced Micro Devices, Inc."`.
13. **Сохранение файлов подкачки на `D:` / `E:` (`launcher/src-tauri/src/platform/windows/checks.rs`):** скрипт автофикса переводит существующие тома из `PagingFiles` в `0 0` вместо их удаления ради одного `C:\pagefile.sys`.
14. **Проверка `out.is_null()` в `xg::tiling` (`crates/larp-hle/src/modules/xg.rs`).**
15. **Общий `Arc<Dsp>` между таблицей подключений и активными потоками (`crates/larp-hle/src/modules/dsp.rs`).**
16. **Выравнивание `> 64 КиБ` и снятие региона при `XMemAllocDefault / XMemFreeDefault(..., ALLOC_32BIT)` (`xmem.rs`, `regions::unreserved`).**
17. **Защита `GetModuleFileNameW/A` от `null`, `size == 0` и нечётного выравнивания `LPWSTR` (`kernel.rs`).**
18. **Безопасная индексация `p.layout.get(a.param)` в `apps/larp/src/translate.rs`.**
19. *(Включено в п. 11 — `save_import.rs` `AlreadyExists` & NTFS case-insensitivity).*
20. **Защита от наследования `share_mode(0)` блокировок дочерними процессами (`platform/windows/lease.rs`):** `SetHandleInformation` + сериализация `SPAWN_LOCK`.
21. **Границы `min`/`max` числовых полей и откат UI при ошибке `saveConfig()` (`launcher/src/controls.ts`, `pages/settings.ts`).**
22. **Исправление `perf_alerts` `'default'` и переход `desktop::open` с `explorer.exe` на Win32 `ShellExecuteW` (`controls.ts`, `platform/windows/desktop.rs`).**
- **Дополнительно:** исправлен сброс `held_raw_bufs`, `fed_table_srv_cache`, `placeholder_slots` и `null_shape_slots` в `draw.rs::rollback_table_slots`.

---

## 5. Критические инварианты для дальнейшей разработки (НЕ НАРУШАТЬ!)

> [!WARNING]
> При любых будущих правках кода локальный агент обязан соблюдать следующие 4 инварианта, проверяемые контрактными тестами:

1. **Инвариант `RUNTIME_ONLY` в `crates/larp-gpu/src/pipeline/manifest.rs`:**
   - Любая новая runtime-переменная окружения `LARP_*` (которая не меняет байткод транслируемых шейдеров или описание D3D12 PSO) **обязана** быть добавлена в массив `RUNTIME_ONLY` в `crates/larp-gpu/src/pipeline/manifest.rs` **И** в список внутри юнит-теста `nonrt_vram_switches_preserve_blob_and_manifest_identity` в том же файле. Иначе переменная будет сбрасывать `warm-manifest-v2-*.bin`, а тест упадёт.
2. **Инвариант `MANAGED_LARP_ENV_KEYS` в `launcher/src-tauri/src/process/`:**
   - Если `prepare_command` в `launcher/src-tauri/src/process/environment.rs` начинает выставлять новую переменную `LARP_*`, её имя нужно добавить в `MANAGED_LARP_ENV_KEYS` (проверяется контрактным тестом в `tests_launch.rs`).
3. **Инвариант 13 локалей (`launcher/tests/localization.test.mjs`):**
   - Тест парсит AST всех `launcher/src/**/*.ts` и Rust-исходников `launcher/src-tauri/src/*.rs`. Любая новая UI-строка в `t(...)` / `tx(...)` или диагностическое сообщение бэкенда должны быть переведены во всех 13 файлах `launcher/src/locales/*.ts` (`ar`, `de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `tr`, `zh-CN`, `zh-TW`). В `ru.ts` бренд пишется **`БУХЛО`**, в остальных 12 локалях и английских ключах — **`BUHLO`**.
4. **Инвариант единой версии и чистого Git-дерева при релизе (`scripts/build-release.ps1`):**
   - Версия в `launcher/src-tauri/Cargo.toml`, `launcher/src-tauri/Cargo.lock`, `launcher/src-tauri/tauri.conf.json`, `launcher/package.json` и верхнем заголовке `## X.Y.Z` в `CHANGELOG.md` должна совпадать один-в-один (сейчас `0.8.0`).
   - Скрипт `build-release.ps1` проверяет `BUHLO-BUILD-ID:<commit12>-<UTCtimestamp>;` внутри обоих `.exe` до и после упаковки в ZIP и отказывается собирать грязное git-дерево без флага `-AllowDirty`.

---

## 6. Шпаргалка команд для локального агента на домашнем ПК

### Клонирование и запуск всех тестов
```powershell
git clone https://github.com/zloyBarsuk12/buhlo.git
cd buhlo

# 1. Тесты всех крейтов движка и CLI buhlo.exe (~2 310 тестов)
cargo test --workspace --lib
cargo test -p larp --bins
cargo test -p larp --test shader_output

# 2. Тесты веб-интерфейса лаунчера (222 теста) и сборка фронтенда
cd launcher
pnpm install --frozen-lockfile
pnpm test
pnpm run build

# 3. Тесты Rust-бэкенда Tauri (348 тестов)
cd src-tauri
cargo test
cd ..\..
```

### Полная релизная сборка под домашний ПК (RTX 5080 + Ryzen 7 7800X3D)
*(Требуются: `rustup` toolchain `stable` 1.89+, MSVC C++ Build Tools, Windows 10/11 SDK с `dxc.exe`, Node.js + `pnpm` в `PATH`)*:
```powershell
# Собирает ОБА архива в папку dist\:
# - dist\buhlo-7800x3d-rtx5080-win64.zip (-C target-cpu=znver4 + Fat-LTO)
# - dist\buhlo-win64.zip (-C target-cpu=x86-64-v3 + Fat-LTO)
# - dist\SHA256SUMS.txt
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-release.ps1 -SkipInstaller -WithZnver4
```

### Полезные переменные окружения для тонкой отладки на домашнем ПК
- `LARP_GPU_UPLOAD=auto` (`1` — принудительно включить прямой ReBAR `D3D12_HEAP_TYPE_GPU_UPLOAD`, `0` — отключить для A/B сравнения)
- `LARP_WATCH_HOT_BYPASS=1` (`0` — отключить 8-кадровый VEH cooldown на горячих 64 КБ блоках)
- `LARP_ASYNC_CLOSE=1` (`0` — синхронное закрытие `ID3D12GraphicsCommandList::Close()`)
- `LARP_INFLATE_CACHE_MB=768` (ручное переопределение размера RAM-кэша DirectStorage; по умолчанию на 7800X3D с 32 ГБ ОЗУ автовыбирается `768`, на 48+ ГБ — `1024`)
- `LARP_XMA_SIMD=1` (`0` — скалярное декодирование XMA2 вместо `AVX-512F` / `AVX2+FMA`)
- Горячие клавиши в игре: **`F9`** — оверлей FPS / времени кадра / VRAM, **`F10`** — живое меню настроек (DLSS, MFG 2×–4×, дальность прорисовки), **`F11`** — `Perf Alerts`.
