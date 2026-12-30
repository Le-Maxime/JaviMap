# JaviMap — GTA6 内置地图 (GTA6 Built-in Map Assistant)

An in-game interactive map & checklist overlay for **GTA6 PC Story Mode (offline single-player only)**. Built for the **ViceHook 0.31.0+** mod ecosystem, with first-class support for both **LMB / LarpMoreBetter** and **VODKA / Vodka Continued**.

> **ONLY for offline Story Mode. NEVER use in GTA Online / multiplayer.**

JaviMap puts the full community map into the game: 5,246 spots across 69 categories, searchable without Alt-Tabbing, with native GPS waypoints, photos, Chinese/English UI, progress checkmarks, controller and mouse support.

## Download / 下载

- **GitHub Release (recommended)**: https://github.com/ctform/JaviMap/releases/tag/v0.8.1
- **Official guide / AI one-click install**: https://javimap.app.workbuddy.host/?sharecode=EHDGGNS66O
- **Mod listing**: https://gta6-mods.io/mods/javimap-built-in-map-assistant-5-199-spots-gps-waypoints-en
- Archive: `javimap-v0.8.1.zip`

### AI one-click install

Paste this into any AI agent that can operate files on your PC:

> 请帮我安装 GTA6 内置地图（JaviMap v0.8.1）：下载并解压
> https://github.com/ctform/JaviMap/releases/download/v0.8.1/javimap-v0.8.1.zip
> 然后读取包里的 `AI_INSTALL.md`，严格按它合并到我的 GTA 游戏 mods 目录，保留已有 `progress.json`。找不到目录或下载失败就先问我，不要猜。

## Supported launchers / 支持的启动器

| Launcher family | Input backend | Status |
| --- | --- | --- |
| **LMB / LarpMoreBetter** (ViceHook 0.31.0+) | `relay` (default `auto`) — bundled `javimap-raw-reader.exe` for the panel cursor; while the panel is open the ASI filters mouse packets out of the game's `GetRawInputData` reads (never unregistering raw input), so camera isolation works without disturbing keyboard mappings | Tested in LMB; camera isolation without stealing game/larp mouse input |
| **VODKA** original (`vodka.exe`) | `relay` | VODKA mouse work contributed by Xurkon; tested in VODKA |
| **Vodka Continued** (`vodka-continued.exe`, v1.1.2) | `relay` | Tested locally: cursor, clicks, wheel and camera isolation |
| **VODKA Legacy** (`vodka-legacy.exe`) | `relay` | Recognized automatically; best-effort |
| Other ViceHook 0.31.0+ hosts | `auto` → `relay` | Separate reader process never registers raw input in the game process |

Default `input_mode.txt` is `auto` and no manual setup is needed on first run. You can override it live by editing `mods/scripts/random-event-tracker/input_mode.txt` while the game is running:

- `auto` — `relay` on **every** host (new in v0.8.0: in-process raw mouse steals LMB/larp_hle's own raw-input registration)
- `legacy` — manual fallback only: in-process raw mouse inside the game process (can make the game lose mouse input on LMB)
- `relay` — separate `javimap-raw-reader.exe` process; `javimap-raw-reader.exe` must stay beside the ASI

The file is re-read every 500 ms. Changes appear in `ViceHook.log` as `JaviMap input adapter: mode ... -> ...`. Switching raw-input ownership at runtime can be disruptive on some hosts; if input stops responding, restart the game.

### VODKA notes

- Keep `javimap-raw-reader.exe` **beside** `gta6-map-pad-hold.asi` in the mods folder; it is included in the release zip.
- VODKA's automatic **F6 cursor release** depends on a build-specific signature. If the signature is unavailable, JaviMap logs `state signature unavailable`; mouse isolation still works, but press F6 manually if needed.
- Stock TrueKeys may still own the cursor/camera. The optional TrueKeys 0.6.2 cooperation patch is documented in [docs/vodka-mouse-input.md](docs/vodka-mouse-input.md).

## Bugfix in v0.8.1 / v0.8.1 修复说明

- **LMB 鼠标视角隔离与切人冲突修复 / LMB camera isolation & character-switch fix**: In v0.8.0 on LMB/larp_hle, `larp_isolate` detached and re-registered process-wide mouse raw input (`RIDEV_REMOVE` / `RIDEV_INPUTSINK`) whenever the panel opened or closed, which broke larp's keyboard/mouse mapping (holding Right no longer opened the character switch wheel and switch popups could appear unexpectedly). v0.8.1 removes that registration churn: the panel cursor still comes from the separate `javimap-raw-reader.exe`, and while the panel is open the ASI only filters `RIM_TYPEMOUSE` packets from the game executable's `GetRawInputData` calls (keyboard input and all other reads pass through untouched). VODKA behavior is unchanged.

## What's new in v0.8.0 / v0.8.0 更新内容

- **Mouse input rework / 鼠标输入重做** — `auto` now always uses the external `javimap-raw-reader.exe` (relay) on every host, never registering raw input in the game process; on LMB/larp_hle the panel also filters mouse reads in-game (refined in v0.8.1) so camera isolation works without resetting larp mouse registration. Lower cursor latency: reader waits on `MsgWaitForMultipleObjects` (no timer-granularity sleep) and relay coalesces motion at 2 ms.

1. **Controller on-screen keyboard / 手柄虚拟键盘** — `X` opens search with a QWERTY + digits keyboard in the right card; D-Pad/sticks move, `A` types, pinyin candidates on a row above (`LB/RB` switch), `B` finishes. Keyboard `F` keeps the old typing flow.
2. **Nearby Radar / 附近雷达** — now the **second tab, right after Overview**. Two-column page like the category lists: left compact radar card (10 nearest spots by straight-line distance, refresh, collapsible category filters — 4 buckets 2×2 + yellow loot boxes / SCOOP containers, on by default off for the boxes), right the same detail card as other entries (photo/map, tags, coordinates, nearby landmark, scrollable text, set-waypoint / mark-done buttons). A **Include done / 包含已完成** switch sits next to the page title (independent, off by default). Confirm gestures: tap `A` once = set destination, tap `A` again on the same item = clear it (stays on the radar), hold `A` ~0.5 s / `Space` = mark done, `Y` = open its category page (footer hint 「跳转详情页」; the detail card's 设为目的地/取消目的地 button does the same). Closing the panel on the radar page and reopening returns to the radar page instead of jumping to the item's list page. The old random roll is a small 「抽一个」 button at the top right; keyboard `R` still rolls.
3. **Distance everywhere** — list rows and the detail card show "离你 520 米"; category lists can be sorted by distance (`G` or the chips row: Left/Right on a row enters it — a 「←→ 排序/筛选」 hint sits left of the chips, the list row dims, the footer switches to ←→ choose / `A` confirm / ↑↓ back to list. The four chips are equal single-select options and moving onto one applies it at once: 按距离 = 全部 + distance sort, 全部/未完成/已完成 = default order + that filter; the active chip uses the same pink accent as the others. Up/Down never enter the chips row from the list; leaving the chips row with Up/Down selects the last/first row in one press. After a new sort/filter the list jumps back to the top and is left with no row selected (right card shows a 「未选中条目」 placeholder) unless the destination is in this list — then the list focuses the destination).
4. **Destination HUD / 目的地悬浮条** — with the panel closed, the top of the screen shows the destination name and distance, turning green "已到达" within 30 m (Settings row 3). 10 s after arriving the HUD hides itself automatically with a small white star firework (no check mark, no setting; the destination stays set, and it comes back if you leave the 30 m zone and return; while the auto-complete countdown is filling it stays until the burst). The HUD is pinned to the true screen top and is unaffected by UI scale.
5. **Auto-complete on arrival / 到达自动标记完成** (Settings row 4, off by default; when on, a countdown slider row appears below it, 5–60 s, default 10 s, ←/→ ±5 s or `A` +5 s) — inside 20 m the HUD pill's own background fills from left to right (soft pink→magenta tint with a thin bright leading edge, computed every frame from the tick clock so it stays smooth; the text stays champagne on top and the green arrived styling is suppressed while auto-complete is on, so nothing clashes); when the countdown ends the pill bursts in place — flash, pill-shaped ring, two round ripples and a dozen droplets in the same pink palette — and a GTA-style white check mark with a black outline pops in at the HUD position (overshoot, short hold, then scales up and fades out); the spot is marked done and the destination clears.
6. **`/` search shortcut + recent searches** — `/` (or numpad `÷`) opens the panel straight into search even when closed; up to 6 recent queries are listed on an empty search page (click, number keys `1-6`, pad up/down + `A`).
7. **UI scale + Host scale / 界面缩放 + 宿主缩放系数** — UI scale (Settings row 5 or numpad `-`/`+`) scales the panel around the true screen centre at any percentage. **Host scale** (Settings row 6: 100% / 125% / 150%) compensates hosts whose overlay is stretched by Windows display scaling (VODKA 1.5× → 150%).
8. **Detail scrolling + controller split** — `PgDn` / `Ctrl+↑↓` / wheel over the card; **right stick now only scrolls the detail card content, left stick moves the UI list** (consistent across lists and the radar page). Scrollbar and ↑↓ markers show when there is more text.
9. **Settings simplified / 设置页精简** — 7 rows: Language, Custom yellow pin, Destination HUD, Auto-complete on arrival, UI scale, Host scale, Reset. Native GPS waypoint is always on; the old "allow repeat" switch is gone (random only picks unfinished spots); pad `Y` no longer rolls a random pick.
10. **Data refresh (gta6map.io, 2026-12-30) / 数据刷新** — now **5,246 entries / 69 categories** (+187): hidden packages 145 (+71, complete sets), yellow loot boxes 1,093 (+28), SCOOP containers 404 (+23), random events 267 (+23, e.g. 后备箱挑战 / 载短吻鳄的面包车 / 游客的相机), easter eggs 201 (+23, incl. 兰托礁岛 BDSM 房间 / 刑讯室 / 拒冲成员二维码 2·12·14·18), safes 207 (+11), standout vehicles 288 (+3: 草蛉小蛮牛 / 塞勒丽卡高尔夫球车 / 黑龙野鸭), rare animals 45 (+2, 白化美国短吻鳄 4/5·5/5), magazines 129 (+3), luxury watches 43 (+1), gun collection 128 (+1, 诅咒刀), races 54 (+1); removed 3 upstream entries (路边逮捕 merged into one 8-block entry, 警猫 moved to easter eggs, 旧剪贴簿 dropped). Also fixed: 丰满爱时吉 guide text (must enter the store front door, then the west side door inside), standout-vehicle English descriptions after the upstream page redesign, double book-title brackets in magazine refresh notes, and leftover English names (海龟角发电站 / 跨界拉力赛环路).
11. **Keyboard ergonomics** — `WASD` moves the focus like the arrow keys (still letters while typing in search), `T` / `B` jump to the first / last entry (Home/End kept), main-keyboard `-` / `=` adjust the UI scale like numpad `-` / `+`; footer hints updated (`WASD/方向键`, `T/B`, `-/=`). Reopening the panel with no destination keeps the list unselected at the top (no stale last-selected jump).

## What's new in v0.7.3 / 更新内容

1. **Runtime input adapter / 运行时输入适配器**
   - One build now handles both **ViceHook/LMB** and **VODKA/Vodka Continued**.
   - `auto` / `legacy` / `relay` can be switched live via `input_mode.txt` (in v0.8.0 `auto` resolves to `relay` on every host).
   - Lower input latency: 2 ms polling and ~4 ms event coalescing; raw packets no longer flood the Lua UI.
2. **4,999 spots / 69 categories**
   - New categories: **Fixed Helicopter Spawns** (1), **Messages in Bottles** (6), **Scuba Gear Spots** (4).
   - Easter eggs expanded to **175**, including the five nude-party locations.
   - Category and list ordering reworked by player interest: vehicles → Randy → Moses → helicopter spawns; collectibles prioritize guns, safes, packages, Kenton, watches, bottles, NoFlushers, murals.
3. **Search & naming audit**
   - All Chinese titles follow the **in-game official names** (e.g. 佩嘉西奔牛, 欧斯洛扼喉); player nicknames are search aliases in the description, not title changes.
   - Search fixes for 斗牛/捷豹/Calique/水肺 and tag search; English ranking keeps `buck` → `Unique Buck` first.
4. **Retains the v0.7.2 mission/vehicle audit**: Randy's full 17-car list, Moses 6-car chain vs bonus bike, Wyman's 15 parts, NoFlushers 10/15, 1010 murals, Kitty Litter Labs, and corrected Kenton set.

![Nearby Radar](screenshots/en-nearby-radar.jpg)
![Controller on-screen keyboard](screenshots/en-controller-keyboard.jpg)
![Distance sort and filter chips](screenshots/en-distance-sort.jpg)
![Settings - auto-complete & scaling](screenshots/en-settings-v080.jpg)

## Highlights / 功能亮点

- **Native GPS**: select an entry to place a real game GPS waypoint; press again to cancel. Checkmarks and the active destination live in `progress.json`, never in game saves.
- **5,246 entries / 69 categories**: random events 267, easter eggs 201, collectibles 3,675 (47 categories), activities 1,103 (20 categories).
- **Photos & thumbnails**: 3,388 photos/weapon/cover images + 1,802 map thumbnails (5,190 entries with images), downloaded and cached inside the ASI (no browser, no Python).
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
   - `mods/javimap-raw-reader.exe` (required by default `auto`/`relay` on all hosts)
   - `mods/scripts/random-event-tracker/` (`main.lua`, `data.json`, `pinyin.json`, `ime.json`, `manifest.ini`, `panel_cfg.json`, `input_mode.txt`)
5. Keep your existing `progress.json`. It is not in the zip and is never overwritten.
6. Launch **Story Mode**, press **`PageUp`** or **`R3 + D-Pad Left`**.

Verify `mods/ViceHook.log`:

```text
content map lua ready: 5246 tasks, 69 groups
gta6-map-pad-hold: registered
JaviMap input adapter: mode=Auto host=... backend=...
```

If the ASI was preloaded by the launcher, restart the game after replacing it. `javimap-raw-reader.exe` must stay beside the ASI.

## Controls / 操作

- **Open/close**: `PageUp` or `R3 + D-Pad Left` (`panel_cfg.json` configurable).
- **Tabs / navigation**: `LB/RB` or `Q/E`; D-Pad, arrow keys or `WASD` (left hand), left/right stick; `LT/RT` or `T` / `B` (or `Home/End`) jump to the first / last entry; lists wrap around. While typing in search, `WASD` are letters as usual.
- **Waypoint**: `A` / `Enter` / left-click (press again to cancel).
- **Mark done**: hold `A` ~0.5 s, `Space`, or the detail-page button.
- **Search**: `X` / `F` / `/` (also from the closed panel); English direct typing, Chinese pinyin IME; `Ctrl+V` paste; recent searches on the empty search page.
- **Random unfinished**: `R` (keyboard) or the 「抽一个」 button on the Nearby Radar page. **Back**: controller `B`, keyboard `Backspace` / `Esc`, or right-click.
- **Sort by distance**: `G` inside a category list, or the chips row with Left/Right (moving onto a chip applies it; moving onto 全部/未完成/已完成 restores the default order; `A` on 按距离 toggles sort; Up/Down go back to the rows). New criteria jump to the top and unselect the row unless the destination is pinned in this list. **Scroll detail**: wheel over the card, right stick, `PgDn`; left stick moves lists, right stick scrolls detail only.
- **Nearby Radar**: `A` tap = set / clear waypoint, hold `A` / `Space` = mark done, `Y` = open the item's category page; fold the category filters with the 「收起筛选」 button.
- **UI scale**: numpad `-` / `+`, main-keyboard `-` / `=`, or Settings (screen-centred). **Host scale**: Settings 100% / 125% / 150% for DPI-stretched hosts (VODKA 1.5× → 150%).
- **Reopen**: the panel jumps to your active destination entry if one is set; otherwise it stays on the current/top list with no row selected.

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
