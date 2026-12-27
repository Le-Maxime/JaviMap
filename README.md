# JaviMap — GTA6 内置地图 (GTA6 Built-in Map Assistant)

An in-game interactive map & checklist overlay for **GTA6 PC Story Mode (offline single-player only)**. Built for the **ViceHook 0.31.0+** mod ecosystem, with first-class support for both **LMB / LarpMoreBetter** and **VODKA / Vodka Continued**.

> **ONLY for offline Story Mode. NEVER use in GTA Online / multiplayer.**

JaviMap puts the full community map into the game: 4,999 spots across 69 categories, searchable without Alt-Tabbing, with native GPS waypoints, photos, Chinese/English UI, progress checkmarks, controller and mouse support.

## Download / 下载

- **GitHub Release (recommended)**: https://github.com/ctform/JaviMap/releases/tag/v0.7.3
- **Official guide / AI one-click install**: https://javimap.app.workbuddy.host/?sharecode=EHDGGNS66O
- **Mod listing**: https://gta6-mods.io/mods/javimap-built-in-map-assistant-5-199-spots-gps-waypoints-en
- Archive: `javimap-v0.7.3.zip`

### AI one-click install

Paste this into any AI agent that can operate files on your PC:

> 请帮我安装 GTA6 内置地图（JaviMap v0.7.3）：下载并解压
> https://github.com/ctform/JaviMap/releases/download/v0.7.3/javimap-v0.7.3.zip
> 然后读取包里的 `AI_INSTALL.md`，严格按它合并到我的 GTA 游戏 mods 目录，保留已有 `progress.json`。找不到目录或下载失败就先问我，不要猜。

## Supported launchers / 支持的启动器

| Launcher family | Input backend | Status |
| --- | --- | --- |
| **LMB / LarpMoreBetter** (ViceHook 0.31.0+) | `legacy` — in-process raw mouse | Preserves the v0.7.2 path; recommended auto choice |
| **VODKA** original (`vodka.exe`) | `relay` — bundled `javimap-raw-reader.exe` + input filter | VODKA mouse work contributed by Xurkon; tested in VODKA |
| **Vodka Continued** (`vodka-continued.exe`, v1.1.2) | `relay` | Tested locally: cursor, clicks, wheel and camera isolation |
| **VODKA Legacy** (`vodka-legacy.exe`) | `relay` | Recognized automatically; best-effort |
| Other ViceHook 0.31.0+ hosts | `auto` → `legacy` | Best-effort; use `legacy` if the host owns raw mouse input |

The ASI auto-detects the host and picks a backend. You can override it live by editing `mods/scripts/random-event-tracker/input_mode.txt` while the game is running:

- `auto` — VODKA family → `relay`; other hosts → `legacy`
- `legacy` — in-process raw mouse; required for LMB camera isolation
- `relay` — separate `javimap-raw-reader.exe`; used for VODKA

The file is re-read every 500 ms. Changes appear in `ViceHook.log` as `JaviMap input adapter: mode ... -> ...`. Switching raw-input ownership at runtime can be disruptive on some hosts; if input stops responding, restart the game.

### VODKA notes

- Keep `javimap-raw-reader.exe` **beside** `gta6-map-pad-hold.asi` in the mods folder; it is included in the release zip.
- VODKA's automatic **F6 cursor release** depends on a build-specific signature. If the signature is unavailable, JaviMap logs `state signature unavailable`; mouse isolation still works, but press F6 manually if needed.
- Stock TrueKeys may still own the cursor/camera. The optional TrueKeys 0.6.2 cooperation patch is documented in [docs/vodka-mouse-input.md](docs/vodka-mouse-input.md).

## What's new in v0.7.3 / 更新内容

1. **Runtime input adapter / 运行时输入适配器**
   - One build now handles both **ViceHook/LMB** and **VODKA/Vodka Continued**.
   - `auto` chooses the safe backend per host; `legacy`/`relay` can be switched live via `input_mode.txt`.
   - Lower input latency: 2 ms polling and ~4 ms event coalescing; raw packets no longer flood the Lua UI.
2. **4,999 spots / 69 categories**
   - New categories: **Fixed Helicopter Spawns** (1), **Messages in Bottles** (6), **Scuba Gear Spots** (4).
   - Easter eggs expanded to **175**, including the five nude-party locations.
   - Category and list ordering reworked by player interest: vehicles → Randy → Moses → helicopter spawns; collectibles prioritize guns, safes, packages, Kenton, watches, bottles, NoFlushers, murals.
3. **Search & naming audit**
   - All Chinese titles follow the **in-game official names** (e.g. 佩嘉西奔牛, 欧斯洛扼喉); player nicknames are search aliases in the description, not title changes.
   - Search fixes for 斗牛/捷豹/Calique/水肺 and tag search; English ranking keeps `buck` → `Unique Buck` first.
4. **Retains the v0.7.2 mission/vehicle audit**: Randy's full 17-car list, Moses 6-car chain vs bonus bike, Wyman's 15 parts, NoFlushers 10/15, 1010 murals, Kitty Litter Labs, and corrected Kenton set.

![JaviMap home](screenshots/zh-home.png)
![Chinese search](screenshots/zh-search.png)
![Gun collection tags](screenshots/zh-gun-tags.png)
![Hidden packages](screenshots/zh-hidden-packages.png)
![Randy wish list](screenshots/zh-randy-wishlist.png)
![English UI](screenshots/en-home.png)

## Highlights / 功能亮点

- **Native GPS**: select an entry to place a real game GPS waypoint; press again to cancel. Checkmarks and the active destination live in `progress.json`, never in game saves.
- **4,999 entries / 69 categories**: random events 238, easter eggs 175, collectibles 3,488 (47 categories), activities 1,098 (20 categories).
- **Photos & thumbnails**: 2,904 photos/weapon/cover images + 2,038 map thumbnails, downloaded and cached inside the ASI (no browser, no Python).
- **Bilingual UI**: Auto follows Windows; Chinese pinyin IME + paste, English ranking and search aliases.
- **Controller + mouse**: Xbox/PlayStation prompts, mouse cursor, wheel scroll, full input isolation (**START cannot be intercepted**).
- **Colored tags & series ordering**: weapon source, magazine cosmetic type, vehicle access (直接开 / 已上锁 / 需克隆器), mission-specific tags.
- **No Python / no VC++ runtime**: static-CRT Rust ASI; the only helper executable is the small VODKA raw-input reader included in the zip.

## Install / 安装

1. Close the game completely.
2. Install **ViceHook 0.31.0+** (ViceMenu or ViceLua) if your launcher does not already provide it.
3. Extract the zip and merge its `mods/` folder into the game's existing `mods/` folder — the one containing `ViceHook.dll`. Do **not** create `mods/scripts/scripts/`.
4. The package contains:
   - `mods/gta6-map-pad-hold.asi`
   - `mods/javimap-raw-reader.exe` (VODKA relay)
   - `mods/scripts/random-event-tracker/` (`main.lua`, `data.json`, `pinyin.json`, `ime.json`, `manifest.ini`, `panel_cfg.json`, `input_mode.txt`)
5. Keep your existing `progress.json`. It is not in the zip and is never overwritten.
6. Launch **Story Mode**, press **`PageUp`** or **`R3 + D-Pad Left`**.

Verify `mods/ViceHook.log`:

```text
content map lua ready: 4999 tasks, 69 groups
gta6-map-pad-hold: registered
JaviMap input adapter: mode=Auto host=... backend=...
```

If the ASI was preloaded by the launcher, restart the game after replacing it. For VODKA, `javimap-raw-reader.exe` must stay beside the ASI.

## Controls / 操作

- **Open/close**: `PageUp` or `R3 + D-Pad Left` (`panel_cfg.json` configurable).
- **Tabs / navigation**: `LB/RB` or `Q/E`; D-Pad, arrows, left/right stick; `LT/RT` or `Home/End` jump to ends; lists wrap around.
- **Waypoint**: `A` / `Enter` / left-click (press again to cancel).
- **Mark done**: hold `A` ~0.5 s, `Space`, or the detail-page button.
- **Search**: `X` / `F`; English direct typing, Chinese pinyin IME; `Ctrl+V` paste.
- **Random unfinished**: `Y` / `R`. **Back**: `B` / `Esc` / right-click.
- **Reopen**: the panel jumps back to your active destination entry.

## Known limits

- Offline Story Mode only. **Never use in GTA Online.**
- Controller **START** cannot be intercepted by the framework; use `PageUp` or the chord to close.
- Street-spawn cars, random events and some mission vehicles have prerequisites/probabilities; see each entry.
- The visible cursor updates on the game's render frames. On a 4K VODKA session around 37 fps, the cursor cannot exceed that; input latency/coalescing are optimized, not the game's frame rate.
- Some community-sourced easter-egg markers are approximate; their descriptions say so.

## Credits

- VODKA mouse input work: **Xurkon** ([PR #1](https://github.com/ctform/JaviMap/pull/1)), with the raw-input suggestion adapted from LightEastDS / TrueKeys.
- Data: gta6map.io, GTA6Help / GTAVIMap and community contributors. See the in-package `数据来源与许可.md` and `CREDITS_EN.md`.
- Built on ViceHook 0.31+; tested with LMB / LarpMoreBetter and Vodka Continued 1.1.2.
