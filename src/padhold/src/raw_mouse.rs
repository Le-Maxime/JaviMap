//! 原始输入鼠标采集（独立后台线程，约 200Hz 轮询消息队列）。
//!
//! 为什么不用 getMouseState 的 x/y：开启 VH_BLOCK_MOUSE_POINTER 后 ViceHook 的 pointerStep
//! 用物理像素的 MSLLHOOKSTRUCT.pt 减逻辑像素的 GetCursorPos，在 150% DPI 下每次移动都多出固定
//! 偏移，把虚拟指针推到 (1,1) 卡死。
//! 这里直接收 WM_INPUT 的硬件相对位移（lLastX/lLastY）与原始按键/滚轮标志，不受光标裁剪或
//! 锁定影响；自己累积归一化位置并夹在 0..1，向反方向移动立即回落，绝不卡死。

use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

type Hwnd = *mut c_void;

static LEGACY_GENERATION: AtomicU64 = AtomicU64::new(0);
static LEGACY_WINDOW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

#[repr(C)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }

#[repr(C)]
struct Msg {
    hwnd: Hwnd, message: u32, wparam: usize, lparam: isize,
    time: u32, pt_x: i32, pt_y: i32, lprivate: u32,
}

#[repr(C)]
struct RawInputDevice {
    usage_page: u16, usage: u16, flags: u32, hwnd: Hwnd,
}

#[link(name = "user32")]
extern "system" {
    fn CreateWindowExW(ex_style: u32, cls: *const u16, name: *const u16, style: u32,
                       x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: *mut c_void,
                       inst: *mut c_void, param: *mut c_void) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
    fn RegisterRawInputDevices(rids: *const RawInputDevice, n: u32, cb_size: u32) -> i32;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn GetRawInputData(h: usize, cmd: u32, data: *mut u8, size: *mut u32, hdr_size: u32) -> u32;
    fn GetForegroundWindow() -> Hwnd;
    fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
    fn GetClientRect(hwnd: Hwnd, r: *mut Rect) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn Sleep(ms: u32);
}

const WS_POPUP: u32 = 0x8000_0000;
const RIDEV_INPUTSINK: u32 = 0x0000_0100;
const RIDEV_REMOVE: u32 = 0x0000_0001;
const RID_INPUT: u32 = 0x1000_0003;
const WM_INPUT: u32 = 0x00FF;
const PM_REMOVE: u32 = 1;

const RI_MOUSE_LEFT_BUTTON_DOWN: u16 = 0x0001;
const RI_MOUSE_LEFT_BUTTON_UP: u16 = 0x0002;
const RI_MOUSE_RIGHT_BUTTON_DOWN: u16 = 0x0004;
const RI_MOUSE_RIGHT_BUTTON_UP: u16 = 0x0008;
const RI_MOUSE_WHEEL: u16 = 0x0400;

unsafe fn game_client_size_if_foreground() -> Option<(f32, f32)> {
    let fg = GetForegroundWindow();
    if fg.is_null() { return None; }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(fg, &mut pid);
    if pid != GetCurrentProcessId() { return None; }
    let mut rc = Rect { left: 0, top: 0, right: 0, bottom: 0 };
    if GetClientRect(fg, &mut rc) == 0 { return None; }
    let w = (rc.right - rc.left) as f32;
    let h = (rc.bottom - rc.top) as f32;
    if w < 320.0 || h < 180.0 { return None; }
    Some((w, h))
}

unsafe fn unregister(hwnd: Hwnd) {
    let dev = RawInputDevice { usage_page: 1, usage: 2, flags: RIDEV_REMOVE, hwnd };
    RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RawInputDevice>() as u32);
}

pub fn stop() {
    LEGACY_GENERATION.fetch_add(1, Ordering::AcqRel);
    let hwnd = LEGACY_WINDOW.swap(null_mut(), Ordering::AcqRel);
    if !hwnd.is_null() {
        unsafe { unregister(hwnd); }
    }
}

pub fn start(emit_event: usize, log_line: usize) {
    if emit_event == 0 {
        return;
    }
    let emit: unsafe extern "system" fn(*const u8, *const u8) -> i32 =
        unsafe { std::mem::transmute(emit_event) };
    let log: unsafe extern "system" fn(*const u8) = unsafe { std::mem::transmute(log_line) };
    let generation = LEGACY_GENERATION.fetch_add(1, Ordering::AcqRel).wrapping_add(1);

    let _ = std::thread::Builder::new()
        .name("gta6-map-raw-mouse".into())
        .spawn(move || unsafe {
            let cls_w: Vec<u16> = "Static".encode_utf16().chain(std::iter::once(0)).collect();
            let hwnd_raw = CreateWindowExW(
                0, cls_w.as_ptr(), cls_w.as_ptr(), WS_POPUP,
                0, 0, 16, 16, null_mut(), null_mut(), null_mut(), null_mut(),
            );
            if hwnd_raw.is_null() {
                log(b"gta6-map-raw-mouse: window create failed\0".as_ptr());
                return;
            }
            let dev = RawInputDevice { usage_page: 1, usage: 2, flags: RIDEV_INPUTSINK, hwnd: hwnd_raw };
            if RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RawInputDevice>() as u32) == 0 {
                log(b"gta6-map-raw-mouse: RegisterRawInputDevices failed\0".as_ptr());
                DestroyWindow(hwnd_raw);
                return;
            }
            LEGACY_WINDOW.store(hwnd_raw, Ordering::Release);
            if LEGACY_GENERATION.load(Ordering::Acquire) != generation {
                unregister(hwnd_raw);
                if LEGACY_WINDOW.load(Ordering::Acquire) == hwnd_raw {
                    LEGACY_WINDOW.store(null_mut(), Ordering::Release);
                }
                DestroyWindow(hwnd_raw);
                return;
            }
            log(b"gta6-map-raw-mouse: raw input thread ready\0".as_ptr());

            let mut nx: f32 = 0.5;
            let mut ny: f32 = 0.5;
            let mut acc_dx: f32 = 0.0;
            let mut acc_dy: f32 = 0.0;
            let mut acc_wheel: i32 = 0;
            let mut l_held = false;
            let mut r_held = false;
            let mut lc_total: u32 = 0;
            let mut rc_total: u32 = 0;
            let mut sent_lc: u32 = 0;
            let mut sent_rc: u32 = 0;
            let mut was_open = false;
            let mut last_nx = -1.0f32;
            let mut last_ny = -1.0f32;
            let mut last_emit = Instant::now() - Duration::from_millis(200);

            loop {
                if LEGACY_GENERATION.load(Ordering::Acquire) != generation {
                    break;
                }
                // 取消息队列事件，累积位移、滚轮、按键按下计数
                for _ in 0..128 {
                    let mut m = Msg {
                        hwnd: null_mut(), message: 0, wparam: 0, lparam: 0,
                        time: 0, pt_x: 0, pt_y: 0, lprivate: 0,
                    };
                    if PeekMessageW(&mut m, hwnd_raw, 0, 0, PM_REMOVE) == 0 { break; }
                    if m.message == WM_INPUT {
                        let mut size: u32 = 0;
                        GetRawInputData(m.lparam as usize, RID_INPUT, null_mut(), &mut size, 24);
                        if size >= 44 && size <= 64 {
                            let mut buf = [0u8; 64];
                            let got = GetRawInputData(m.lparam as usize, RID_INPUT, buf.as_mut_ptr(), &mut size, 24);
                            if got != u32::MAX && got >= 44 {
                                let dtype = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
                                if dtype == 0 { // RIM_TYPEMOUSE
                                    let btn_flags = u16::from_le_bytes([buf[28], buf[29]]);
                                    let btn_data = i16::from_le_bytes([buf[30], buf[31]]) as i32;
                                    if btn_flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0 { lc_total = lc_total.wrapping_add(1); l_held = true; }
                                    if btn_flags & RI_MOUSE_LEFT_BUTTON_UP != 0 { l_held = false; }
                                    if btn_flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0 { rc_total = rc_total.wrapping_add(1); r_held = true; }
                                    if btn_flags & RI_MOUSE_RIGHT_BUTTON_UP != 0 { r_held = false; }
                                    if btn_flags & RI_MOUSE_WHEEL != 0 { acc_wheel += btn_data; }
                                    let lx = i32::from_le_bytes([buf[36], buf[37], buf[38], buf[39]]);
                                    let ly = i32::from_le_bytes([buf[40], buf[41], buf[42], buf[43]]);
                                    // 过滤极端尖峰（例如切换时的异常包）
                                    if lx.abs() <= 600 { acc_dx += lx as f32; }
                                    if ly.abs() <= 600 { acc_dy += ly as f32; }
                                }
                            }
                        }
                    }
                    DefWindowProcW(m.hwnd, m.message, m.wparam, m.lparam);
                }

                let open = crate::OPEN.load(Ordering::Relaxed);
                let size = game_client_size_if_foreground();
                let mut need_emit = false;
                if !open || size.is_none() {
                    // 面板关或游戏不在前台：清掉暂存的输入，不攒着发
                    was_open = false;
                    acc_dx = 0.0;
                    acc_dy = 0.0;
                    acc_wheel = 0;
                    sent_lc = lc_total;
                    sent_rc = rc_total;
                } else if let Some((cw, ch)) = size {
                    if !was_open {
                        nx = 0.5;
                        ny = 0.5;
                        was_open = true;
                        l_held = false;
                        r_held = false;
                        sent_lc = lc_total;
                        sent_rc = rc_total;
                        acc_dx = 0.0;
                        acc_dy = 0.0;
                        acc_wheel = 0;
                        need_emit = true;
                    }
                    // 灵敏度：原始位移计数 -> 屏幕比例（1.35 倍线性手感，无加速度曲线）
                    const SENS: f32 = 1.35;
                    nx = (nx + acc_dx * SENS / cw).clamp(0.0, 1.0);
                    ny = (ny + acc_dy * SENS / ch).clamp(0.0, 1.0);
                    let d_wheel = acc_wheel;
                    acc_wheel = 0;
                    acc_dx = 0.0;
                    acc_dy = 0.0;

                    let moved = (nx - last_nx).abs() > 0.00015 || (ny - last_ny).abs() > 0.00015;
                    if need_emit
                        || ((moved || d_wheel != 0 || lc_total != sent_lc || rc_total != sent_rc)
                            && last_emit.elapsed() >= Duration::from_millis(4))
                        || last_emit.elapsed() >= Duration::from_millis(120)
                    {
                        let json = format!(
                            "{{\"x\":{:.6},\"y\":{:.6},\"d\":{},\"l\":{},\"r\":{},\"lc\":{},\"rc\":{}}}",
                            nx, ny, d_wheel,
                            if l_held { 1 } else { 0 },
                            if r_held { 1 } else { 0 },
                            lc_total, rc_total,
                        );
                        if let Ok(cs) = std::ffi::CString::new(json) {
                            emit(b"gta6map:mouse\0".as_ptr(), cs.as_ptr() as *const u8);
                        }
                        sent_lc = lc_total;
                        sent_rc = rc_total;
                        last_nx = nx;
                        last_ny = ny;
                        last_emit = Instant::now();
                    }
                }

                Sleep(2);
            }

            unregister(hwnd_raw);
            if LEGACY_WINDOW.load(Ordering::Acquire) == hwnd_raw {
                LEGACY_WINDOW.store(null_mut(), Ordering::Release);
            }
            DestroyWindow(hwnd_raw);
            log(b"gta6-map-raw-mouse: stopped\0".as_ptr());
        });
}

// ---- LMB / larp_hle：面板开着时在游戏进程内拦截 GetRawInputData 的鼠标包（不碰 RIDEV_REMOVE） ----
//
// 为什么不用前两种方案：
// - 0.8.0 原版 larp_isolate 用 RIDEV_REMOVE 摘掉整个进程的鼠标注册，会重置 larp 键鼠状态引发切人 bug；
// - 子类化 larpRawMouseSink / sgaWindowClass 的 WndProc 拦 WM_INPUT 也无效（实测计数 total blocked=0）：
//   larp 有“专用高优先级 Raw Input 线程”，通过消息循环/直接调用 GetRawInputData 读取原始输入缓冲，
//   鼠标输入不走窗口过程的 WM_INPUT 派发。
//
// 本方案：钩主程序 larp-znver5.exe 导入表（IAT）里的 GetRawInputData：
// - 面板开着时，凡是我们调用原函数后检查到 dwType == RIM_TYPEMOUSE（鼠标原始包），就返回读取失败
//   （UINT_MAX），larp 的游戏镜头线程读不到任何鼠标移动，视角完全不转；
// - 键盘包（dwType == RIM_TYPEKEYBOARD）和其他包原封不动返回，键盘/切人逻辑完全不受影响；
// - 面板外部的 javimap-raw-reader.exe 是独立进程，读鼠标不经过游戏进程的这个 IAT，所以地图面板鼠标照常动；
// - 面板关闭时立即恢复所有 IAT 指针为原地址，不残留拦截。不调用任何 RegisterRawInputDevices。


static IAT_ORIG_RAW_DATA: AtomicUsize = AtomicUsize::new(0);
static IAT_HOOK_ACTIVE: AtomicBool = AtomicBool::new(false);
static IAT_HOOK_FAILED: AtomicBool = AtomicBool::new(false);
static BLOCKED_RAW_PACKETS: AtomicU64 = AtomicU64::new(0);
static IAT_SLOTS: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
static IAT_SLOT_N: AtomicUsize = AtomicUsize::new(0);

type GetRawInputDataFn = unsafe extern "system" fn(usize, u32, *mut u8, *mut u32, u32) -> u32;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn VirtualProtect(addr: *mut c_void, size: usize, new_prot: u32, old_prot: *mut u32) -> i32;
}

const RID_INPUT_CMD: u32 = 0x1000_0003;
const RIM_TYPEMOUSE_VAL: u32 = 0;
const PAGE_READWRITE_PROT: u32 = 0x04;

unsafe extern "system" fn filtered_get_raw_input_data(
    h_raw: usize,
    cmd: u32,
    data: *mut u8,
    size: *mut u32,
    hdr: u32,
) -> u32 {
    let orig: GetRawInputDataFn = std::mem::transmute(IAT_ORIG_RAW_DATA.load(Ordering::Acquire));
    let ret = orig(h_raw, cmd, data, size, hdr);
    if IAT_HOOK_ACTIVE.load(Ordering::Acquire) && crate::OPEN.load(Ordering::Relaxed) {
        // Check the packet type from the bytes we just read (only when data buffer is full and big enough)
        if cmd == RID_INPUT_CMD && !data.is_null() && ret != u32::MAX && ret >= 4 && !size.is_null() {
            let dtype = u32::from_le_bytes([
                std::ptr::read_volatile(data),
                std::ptr::read_volatile(data.add(1)),
                std::ptr::read_volatile(data.add(2)),
                std::ptr::read_volatile(data.add(3)),
            ]);
            if dtype == RIM_TYPEMOUSE_VAL {
                BLOCKED_RAW_PACKETS.fetch_add(1, Ordering::Relaxed);
                return u32::MAX;
            }
        }
    }
    ret
}

unsafe fn write_iat_slot(slot_addr: usize, new_val: usize) -> bool {
    if slot_addr == 0 {
        return false;
    }
    let mut old_prot = 0u32;
    if VirtualProtect(slot_addr as *mut c_void, 8, PAGE_READWRITE_PROT, &mut old_prot) == 0 {
        return false;
    }
    std::ptr::write_volatile(slot_addr as *mut usize, new_val);
    let mut dummy = 0u32;
    VirtualProtect(slot_addr as *mut c_void, 8, old_prot, &mut dummy);
    true
}

unsafe fn find_rawdata_iat_slots() {
    if IAT_ORIG_RAW_DATA.load(Ordering::Acquire) != 0 {
        return;
    }
    let target_addr = GetRawInputData as *const () as usize;
    IAT_ORIG_RAW_DATA.store(target_addr, Ordering::Release);
    let base = GetModuleHandleW(null_mut() as *const u16) as usize;
    if base == 0 {
        IAT_HOOK_FAILED.store(true, Ordering::Release);
        return;
    }
    if std::ptr::read_unaligned(base as *const u16) != 0x5A4D {
        IAT_HOOK_FAILED.store(true, Ordering::Release);
        return;
    }
    let e_lfanew = std::ptr::read_unaligned((base + 0x3C) as *const i32) as usize;
    if e_lfanew == 0 || e_lfanew > 0x100000 {
        IAT_HOOK_FAILED.store(true, Ordering::Release);
        return;
    }
    let nt = base + e_lfanew;
    if std::ptr::read_unaligned(nt as *const u32) != 0x4550 {
        IAT_HOOK_FAILED.store(true, Ordering::Release);
        return;
    }
    let opt = nt + 24;
    let magic = std::ptr::read_unaligned(opt as *const u16);
    if magic != 0x20B {
        IAT_HOOK_FAILED.store(true, Ordering::Release);
        return;
    }
    let imp_rva = std::ptr::read_unaligned((opt + 112 + 8) as *const u32) as usize;
    if imp_rva == 0 {
        IAT_HOOK_FAILED.store(true, Ordering::Release);
        return;
    }

    let mut count = 0usize;
    let mut d = 0usize;
    loop {
        let desc = base + imp_rva + d * 20;
        let oft = std::ptr::read_unaligned(desc as *const u32) as usize;
        let name_rva = std::ptr::read_unaligned((desc + 12) as *const u32) as usize;
        let ft = std::ptr::read_unaligned((desc + 16) as *const u32) as usize;
        if name_rva == 0 && ft == 0 {
            break;
        }
        let lookup_rva = if oft != 0 { oft } else { ft };
        let mut i = 0usize;
        loop {
            let val = std::ptr::read_unaligned((base + lookup_rva + i * 8) as *const u64);
            if val == 0 {
                break;
            }
            let slot = base + ft + i * 8;
            if (slot as *const usize).read_volatile() == target_addr && count < IAT_SLOTS.len() {
                IAT_SLOTS[count].store(slot, Ordering::Release);
                count += 1;
            }
            i += 1;
        }
        d += 1;
    }
    IAT_SLOT_N.store(count, Ordering::Release);
}

fn apply_gate(enable: bool) -> bool {
    unsafe {
        find_rawdata_iat_slots();
        let orig = IAT_ORIG_RAW_DATA.load(Ordering::Acquire);
        let n = IAT_SLOT_N.load(Ordering::Acquire);
        if orig == 0 || n == 0 {
            return false;
        }
        let target = if enable { filtered_get_raw_input_data as *const () as usize } else { orig };
        let mut all_ok = true;
        for i in 0..n {
            let slot = IAT_SLOTS[i].load(Ordering::Acquire);
            if !write_iat_slot(slot, target) {
                all_ok = false;
            }
        }
        all_ok
    }
}

/// Returns (code, blocked_total). Same code convention for lib.rs logging:
///  1 = gate active; 2 = gate off (pass-through); -1 = already off/no-op; -2 = hook setup failed.
pub fn larp_isolate(open: bool) -> (i32, u64) {
    if open {
        let ok = apply_gate(true);
        if ok {
            IAT_HOOK_ACTIVE.store(true, Ordering::Release);
            (1, BLOCKED_RAW_PACKETS.load(Ordering::Relaxed))
        } else {
            IAT_HOOK_ACTIVE.store(false, Ordering::Release);
            (-2, BLOCKED_RAW_PACKETS.load(Ordering::Relaxed))
        }
    } else {
        let was = IAT_HOOK_ACTIVE.load(Ordering::Acquire);
        IAT_HOOK_ACTIVE.store(false, Ordering::Release);
        apply_gate(false);
        if was { (2, BLOCKED_RAW_PACKETS.load(Ordering::Relaxed)) } else { (-1, BLOCKED_RAW_PACKETS.load(Ordering::Relaxed)) }
    }
}

/// Plugin unload: always restore original GetRawInputData pointers.
pub fn larp_unisolate_unload() {
    IAT_HOOK_ACTIVE.store(false, Ordering::Release);
    apply_gate(false);
}
