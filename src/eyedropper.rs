use std::sync::mpsc::{self, Receiver};

/// Uruchamia systemową pipetę w osobnym wątku i zwraca kanał z wybranym kolorem RGB
/// (albo `None`, jeśli użytkownik anulował wybór klawiszem Esc lub prawym przyciskiem myszy).
pub fn spawn(repaint: impl FnOnce() + Send + 'static) -> Receiver<Option<[u8; 3]>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let picked = imp::pick_screen_color();
        let _ = tx.send(picked);
        repaint();
    });
    rx
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    type Hwnd = isize;
    type Hdc = isize;
    type Hgdiobj = isize;
    type Hcursor = isize;
    type Hinstance = isize;
    type Wparam = usize;
    type Lparam = isize;
    type Lresult = isize;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: Wparam,
        lparam: Lparam,
        time: u32,
        pt: Point,
    }

    #[repr(C)]
    struct PaintStruct {
        hdc: Hdc,
        f_erase: i32,
        rc_paint: Rect,
        f_restore: i32,
        f_inc_update: i32,
        rgb_reserved: [u8; 32],
    }

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: Hinstance,
        h_icon: Hgdiobj,
        h_cursor: Hcursor,
        hbr_background: Hgdiobj,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: Hgdiobj,
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_x_pels_per_meter: i32,
        bi_y_pels_per_meter: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    #[repr(C)]
    struct BitmapInfo {
        bmi_header: BitmapInfoHeader,
        bmi_colors: [u32; 1],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
        fn UnregisterClassW(name: *const u16, inst: Hinstance) -> i32;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: Hwnd,
            menu: isize,
            inst: Hinstance,
            param: *const c_void,
        ) -> Hwnd;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> Lresult;
        fn PostQuitMessage(code: i32);
        fn LoadCursorW(inst: Hinstance, name: usize) -> Hcursor;
        fn SetCursor(cursor: Hcursor) -> Hcursor;
        fn GetCursorPos(pt: *mut Point) -> i32;
        fn SetCursorPos(x: i32, y: i32) -> i32;
        fn SetCapture(hwnd: Hwnd) -> Hwnd;
        fn ReleaseCapture() -> i32;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        fn SetFocus(hwnd: Hwnd) -> Hwnd;
        fn GetDC(hwnd: Hwnd) -> Hdc;
        fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
        fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
        fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
        fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, val: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn DrawTextW(hdc: Hdc, s: *const u16, count: i32, rc: *mut Rect, fmt: u32) -> i32;
        fn FillRect(hdc: Hdc, rc: *const Rect, brush: Hgdiobj) -> i32;
        fn FrameRect(hdc: Hdc, rc: *const Rect, brush: Hgdiobj) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
        fn DeleteDC(hdc: Hdc) -> i32;
        fn SelectObject(hdc: Hdc, obj: Hgdiobj) -> Hgdiobj;
        fn DeleteObject(obj: Hgdiobj) -> i32;
        fn CreateDIBSection(
            hdc: Hdc,
            bmi: *const BitmapInfo,
            usage: u32,
            bits: *mut *mut u32,
            section: isize,
            offset: u32,
        ) -> Hgdiobj;
        fn BitBlt(
            dst: Hdc,
            dx: i32,
            dy: i32,
            w: i32,
            h: i32,
            src: Hdc,
            sx: i32,
            sy: i32,
            rop: u32,
        ) -> i32;
        fn CreateSolidBrush(color: u32) -> Hgdiobj;
        fn CreatePen(style: i32, width: i32, color: u32) -> Hgdiobj;
        fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> Hgdiobj;
        fn RoundRect(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, rw: i32, rh: i32) -> i32;
        fn ExcludeClipRect(hdc: Hdc, l: i32, t: i32, r: i32, b: i32) -> i32;
        fn SelectClipRgn(hdc: Hdc, rgn: Hgdiobj) -> i32;
        fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
        fn SetTextColor(hdc: Hdc, color: u32) -> u32;
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strike: u32,
            charset: u32,
            out_prec: u32,
            clip_prec: u32,
            quality: u32,
            pitch: u32,
            face: *const u16,
        ) -> Hgdiobj;
        fn GetStockObject(i: i32) -> Hgdiobj;
        fn GdiFlush() -> i32;
    }

    const SM_XVIRTUALSCREEN: i32 = 76;
    const SM_YVIRTUALSCREEN: i32 = 77;
    const SM_CXVIRTUALSCREEN: i32 = 78;
    const SM_CYVIRTUALSCREEN: i32 = 79;

    const WS_POPUP: u32 = 0x8000_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_EX_TOPMOST: u32 = 0x0000_0008;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;

    const GWLP_USERDATA: i32 = -21;
    const SRCCOPY: u32 = 0x00CC_0020;
    const CAPTUREBLT: u32 = 0x4000_0000;
    const IDC_CROSS: usize = 32515;

    const WM_DESTROY: u32 = 0x0002;
    const WM_PAINT: u32 = 0x000F;
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_SETCURSOR: u32 = 0x0020;
    const WM_KEYDOWN: u32 = 0x0100;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_RBUTTONDOWN: u32 = 0x0204;
    const WM_CANCELMODE: u32 = 0x001F;

    const VK_RETURN: usize = 0x0D;
    const VK_ESCAPE: usize = 0x1B;
    const VK_SPACE: usize = 0x20;
    const VK_LEFT: usize = 0x25;
    const VK_UP: usize = 0x26;
    const VK_RIGHT: usize = 0x27;
    const VK_DOWN: usize = 0x28;

    const DT_CENTER: u32 = 0x0001;
    const DT_VCENTER: u32 = 0x0004;
    const DT_SINGLELINE: u32 = 0x0020;
    const DT_LEFT: u32 = 0x0000;
    const TRANSPARENT: i32 = 1;
    const NULL_BRUSH: i32 = 5;
    const PS_SOLID: i32 = 0;

    const GRID: i32 = 13;
    const CELL: i32 = 12;
    const GRID_PX: i32 = GRID * CELL; // 156
    const PAD: i32 = 10;
    const CARD_W: i32 = GRID_PX + PAD * 2; // 176
    const CARD_H: i32 = GRID_PX + PAD * 2 + 54; // 230
    const OFFSET_X: i32 = 24;
    const OFFSET_Y: i32 = 24;

    const fn colorref(rgb: u32) -> u32 {
        let r = (rgb >> 16) & 0xFF;
        let g = (rgb >> 8) & 0xFF;
        let b = rgb & 0xFF;
        r | (g << 8) | (b << 16)
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    struct State {
        vx: i32,
        vy: i32,
        vw: i32,
        vh: i32,
        snap_dc: Hdc,
        snap_bmp: Hgdiobj,
        snap_old: Hgdiobj,
        snap_bits: *mut u32,
        loupe_dc: Hdc,
        loupe_bmp: Hgdiobj,
        loupe_old: Hgdiobj,
        loupe_bits: *mut u32,
        font_hex: Hgdiobj,
        font_rgb: Hgdiobj,
        cursor: Hcursor,
        cur_x: i32,
        cur_y: i32,
        prev_loupe: Option<Rect>,
        picked: Option<[u8; 3]>,
    }

    impl State {
        fn sample(&self, x: i32, y: i32) -> [u8; 3] {
            let cx = x.clamp(0, self.vw - 1);
            let cy = y.clamp(0, self.vh - 1);
            let px = unsafe {
                *self
                    .snap_bits
                    .add((cy as usize) * (self.vw as usize) + (cx as usize))
            };
            let r = ((px >> 16) & 0xFF) as u8;
            let g = ((px >> 8) & 0xFF) as u8;
            let b = (px & 0xFF) as u8;
            [r, g, b]
        }

        fn loupe_rect(&self, cx: i32, cy: i32) -> Rect {
            let mut left = cx + OFFSET_X;
            let mut top = cy + OFFSET_Y;
            if left + CARD_W > self.vw - 6 {
                left = cx - OFFSET_X - CARD_W;
            }
            if top + CARD_H > self.vh - 6 {
                top = cy - OFFSET_Y - CARD_H;
            }
            left = left.clamp(4, (self.vw - CARD_W - 4).max(4));
            top = top.clamp(4, (self.vh - CARD_H - 4).max(4));
            Rect {
                left,
                top,
                right: left + CARD_W,
                bottom: top + CARD_H,
            }
        }

        fn render_loupe(&mut self, cx: i32, cy: i32) {
            unsafe {
                let dc = self.loupe_dc;
                let bg = CreateSolidBrush(colorref(0x0E160B));
                let full = Rect {
                    left: 0,
                    top: 0,
                    right: CARD_W,
                    bottom: CARD_H,
                };
                FillRect(dc, &full, bg);
                DeleteObject(bg);

                // Powiększona siatka pikseli (bezpośredni zapis do bufora DIB).
                let half = GRID / 2;
                let bg_px: u32 = 0xFF0E_160B;
                for dy in 0..CARD_H {
                    let row = self.loupe_bits.add((dy as usize) * (CARD_W as usize));
                    for dx in 0..CARD_W {
                        *row.add(dx as usize) = bg_px;
                    }
                }
                for gy in 0..GRID {
                    let sy = cy + gy - half;
                    for gx in 0..GRID {
                        let sx = cx + gx - half;
                        let rgb = if sx >= 0 && sy >= 0 && sx < self.vw && sy < self.vh {
                            *self
                                .snap_bits
                                .add((sy as usize) * (self.vw as usize) + (sx as usize))
                        } else {
                            0x0014_2010
                        };
                        let px = (rgb & 0x00FF_FFFF) | 0xFF00_0000;
                        let x0 = PAD + gx * CELL;
                        let y0 = PAD + gy * CELL;
                        for py in 0..CELL {
                            let is_line_y = py == 0;
                            let row = self
                                .loupe_bits
                                .add(((y0 + py) as usize) * (CARD_W as usize));
                            for px_i in 0..CELL {
                                let c = if is_line_y || px_i == 0 {
                                    // Ciemna siatka oddzielająca piksele
                                    let r = (((px >> 16) & 0xFF) * 3 / 4) & 0xFF;
                                    let g = (((px >> 8) & 0xFF) * 3 / 4) & 0xFF;
                                    let b = ((px & 0xFF) * 3 / 4) & 0xFF;
                                    0xFF00_0000 | (r << 16) | (g << 8) | b
                                } else {
                                    px
                                };
                                *row.add((x0 + px_i) as usize) = c;
                            }
                        }
                    }
                }
                GdiFlush();

                // Ramka wokół siatki i celownik centralnego piksela.
                let grid_line = CreateSolidBrush(colorref(0x2C4620));
                let grid_rc = Rect {
                    left: PAD - 1,
                    top: PAD - 1,
                    right: PAD + GRID_PX + 1,
                    bottom: PAD + GRID_PX + 1,
                };
                FrameRect(dc, &grid_rc, grid_line);
                DeleteObject(grid_line);

                let target_x = PAD + half * CELL;
                let target_y = PAD + half * CELL;
                let accent = CreateSolidBrush(colorref(0xBFFA67));
                let target_rc = Rect {
                    left: target_x - 1,
                    top: target_y - 1,
                    right: target_x + CELL + 1,
                    bottom: target_y + CELL + 1,
                };
                FrameRect(dc, &target_rc, accent);
                let inner_dark = CreateSolidBrush(colorref(0x0E1409));
                let inner_rc = Rect {
                    left: target_x,
                    top: target_y,
                    right: target_x + CELL,
                    bottom: target_y + CELL,
                };
                FrameRect(dc, &inner_rc, inner_dark);
                DeleteObject(inner_dark);
                DeleteObject(accent);

                // Podgląd koloru i etykiety #RRGGBB / RGB.
                let [r, g, b] = self.sample(cx, cy);
                let sw_x = PAD;
                let sw_y = PAD + GRID_PX + 12;
                let sw_rc = Rect {
                    left: sw_x,
                    top: sw_y,
                    right: sw_x + 32,
                    bottom: sw_y + 32,
                };
                let sw_brush =
                    CreateSolidBrush((r as u32) | ((g as u32) << 8) | ((b as u32) << 16));
                FillRect(dc, &sw_rc, sw_brush);
                DeleteObject(sw_brush);
                let sw_border = CreateSolidBrush(colorref(0xBFFA67));
                FrameRect(dc, &sw_rc, sw_border);
                DeleteObject(sw_border);

                SetBkMode(dc, TRANSPARENT);
                let old_font = SelectObject(dc, self.font_hex);
                SetTextColor(dc, colorref(0xFFFFFF));
                let hex = wide(&format!("#{r:02X}{g:02X}{b:02X}"));
                let mut hex_rc = Rect {
                    left: sw_x + 42,
                    top: sw_y - 1,
                    right: CARD_W - PAD,
                    bottom: sw_y + 18,
                };
                DrawTextW(
                    dc,
                    hex.as_ptr(),
                    -1,
                    &mut hex_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );

                SelectObject(dc, self.font_rgb);
                SetTextColor(dc, colorref(0x94A886));
                let rgb_txt = wide(&format!("RGB {r}, {g}, {b}"));
                let mut rgb_rc = Rect {
                    left: sw_x + 42,
                    top: sw_y + 16,
                    right: CARD_W - PAD,
                    bottom: sw_y + 34,
                };
                DrawTextW(
                    dc,
                    rgb_txt.as_ptr(),
                    -1,
                    &mut rgb_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                SelectObject(dc, old_font);

                // Zewnętrzna obwódka karty lupy w kolorze Kadr (#BFFA67).
                let pen = CreatePen(PS_SOLID, 2, colorref(0xBFFA67));
                let old_pen = SelectObject(dc, pen);
                let old_brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
                RoundRect(dc, 1, 1, CARD_W - 1, CARD_H - 1, 12, 12);
                SelectObject(dc, old_brush);
                SelectObject(dc, old_pen);
                DeleteObject(pen);

                let _ = DT_CENTER;
            }
        }
    }

    fn update_cursor(hwnd: Hwnd, st: &mut State) {
        let mut pt = Point::default();
        unsafe {
            GetCursorPos(&mut pt);
        }
        let nx = (pt.x - st.vx).clamp(0, st.vw - 1);
        let ny = (pt.y - st.vy).clamp(0, st.vh - 1);
        if nx == st.cur_x && ny == st.cur_y && st.prev_loupe.is_some() {
            return;
        }
        st.cur_x = nx;
        st.cur_y = ny;
        let next = st.loupe_rect(nx, ny);
        unsafe {
            if let Some(prev) = st.prev_loupe {
                InvalidateRect(hwnd, &prev, 0);
            }
            InvalidateRect(hwnd, &next, 0);
        }
        st.prev_loupe = Some(next);
    }

    extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wparam: Wparam, lparam: Lparam) -> Lresult {
        unsafe {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
            if ptr.is_null() {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            let st = &mut *ptr;
            match msg {
                WM_ERASEBKGND => 1,
                WM_SETCURSOR => {
                    SetCursor(st.cursor);
                    1
                }
                WM_MOUSEMOVE => {
                    update_cursor(hwnd, st);
                    0
                }
                WM_LBUTTONDOWN => {
                    let mut pt = Point::default();
                    GetCursorPos(&mut pt);
                    let sx = (pt.x - st.vx).clamp(0, st.vw - 1);
                    let sy = (pt.y - st.vy).clamp(0, st.vh - 1);
                    st.picked = Some(st.sample(sx, sy));
                    ReleaseCapture();
                    DestroyWindow(hwnd);
                    0
                }
                WM_RBUTTONDOWN | WM_CANCELMODE => {
                    st.picked = None;
                    ReleaseCapture();
                    DestroyWindow(hwnd);
                    0
                }
                WM_KEYDOWN => {
                    match wparam {
                        VK_ESCAPE => {
                            st.picked = None;
                            ReleaseCapture();
                            DestroyWindow(hwnd);
                        }
                        VK_RETURN | VK_SPACE => {
                            st.picked = Some(st.sample(st.cur_x, st.cur_y));
                            ReleaseCapture();
                            DestroyWindow(hwnd);
                        }
                        VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                            let mut pt = Point::default();
                            GetCursorPos(&mut pt);
                            match wparam {
                                VK_LEFT => pt.x -= 1,
                                VK_RIGHT => pt.x += 1,
                                VK_UP => pt.y -= 1,
                                VK_DOWN => pt.y += 1,
                                _ => {}
                            }
                            SetCursorPos(pt.x, pt.y);
                            update_cursor(hwnd, st);
                        }
                        _ => {}
                    }
                    0
                }
                WM_PAINT => {
                    let mut ps = PaintStruct {
                        hdc: 0,
                        f_erase: 0,
                        rc_paint: Rect::default(),
                        f_restore: 0,
                        f_inc_update: 0,
                        rgb_reserved: [0; 32],
                    };
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let lr = st.loupe_rect(st.cur_x, st.cur_y);
                    st.prev_loupe = Some(lr);
                    st.render_loupe(st.cur_x, st.cur_y);

                    let pw = ps.rc_paint.right - ps.rc_paint.left;
                    let ph = ps.rc_paint.bottom - ps.rc_paint.top;
                    if pw > 0 && ph > 0 {
                        // Wyklucz obszar lupy przed kopiowaniem tła — zero migotania.
                        let _ = ExcludeClipRect(hdc, lr.left, lr.top, lr.right, lr.bottom);
                        let _ = BitBlt(
                            hdc,
                            ps.rc_paint.left,
                            ps.rc_paint.top,
                            pw,
                            ph,
                            st.snap_dc,
                            ps.rc_paint.left,
                            ps.rc_paint.top,
                            SRCCOPY,
                        );
                        let _ = SelectClipRgn(hdc, 0);
                    }

                    // Zaokrąglony region klipu dla samej karty lupy.
                    let rgn =
                        CreateRoundRectRgn(lr.left, lr.top, lr.right + 1, lr.bottom + 1, 12, 12);
                    let _ = SelectClipRgn(hdc, rgn);
                    let _ = BitBlt(
                        hdc,
                        lr.left,
                        lr.top,
                        CARD_W,
                        CARD_H,
                        st.loupe_dc,
                        0,
                        0,
                        SRCCOPY,
                    );
                    let _ = SelectClipRgn(hdc, 0);
                    DeleteObject(rgn);

                    EndPaint(hwnd, &ps);
                    0
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }
    }

    pub fn pick_screen_color() -> Option<[u8; 3]> {
        unsafe {
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if vw <= 0 || vh <= 0 {
                return None;
            }

            let screen_dc = GetDC(0);
            if screen_dc == 0 {
                return None;
            }

            let snap_dc = CreateCompatibleDC(screen_dc);
            let mut snap_bits: *mut u32 = null_mut();
            let snap_bmi = BitmapInfo {
                bmi_header: BitmapInfoHeader {
                    bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    bi_width: vw,
                    bi_height: -vh,
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: 0,
                    bi_size_image: 0,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                },
                bmi_colors: [0],
            };
            let snap_bmp = CreateDIBSection(screen_dc, &snap_bmi, 0, &mut snap_bits, 0, 0);
            if snap_dc == 0 || snap_bmp == 0 || snap_bits.is_null() {
                if snap_bmp != 0 {
                    DeleteObject(snap_bmp);
                }
                if snap_dc != 0 {
                    DeleteDC(snap_dc);
                }
                ReleaseDC(0, screen_dc);
                return None;
            }
            let snap_old = SelectObject(snap_dc, snap_bmp);
            let blt_ok = BitBlt(
                snap_dc,
                0,
                0,
                vw,
                vh,
                screen_dc,
                vx,
                vy,
                SRCCOPY | CAPTUREBLT,
            );
            GdiFlush();

            let loupe_dc = CreateCompatibleDC(screen_dc);
            let mut loupe_bits: *mut u32 = null_mut();
            let loupe_bmi = BitmapInfo {
                bmi_header: BitmapInfoHeader {
                    bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    bi_width: CARD_W,
                    bi_height: -CARD_H,
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: 0,
                    bi_size_image: 0,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                },
                bmi_colors: [0],
            };
            let loupe_bmp = CreateDIBSection(screen_dc, &loupe_bmi, 0, &mut loupe_bits, 0, 0);
            ReleaseDC(0, screen_dc);

            if blt_ok == 0 || loupe_dc == 0 || loupe_bmp == 0 || loupe_bits.is_null() {
                if loupe_bmp != 0 {
                    DeleteObject(loupe_bmp);
                }
                if loupe_dc != 0 {
                    DeleteDC(loupe_dc);
                }
                SelectObject(snap_dc, snap_old);
                DeleteObject(snap_bmp);
                DeleteDC(snap_dc);
                return None;
            }
            let loupe_old = SelectObject(loupe_dc, loupe_bmp);

            let face_mono = wide("Consolas");
            let face_ui = wide("Segoe UI");
            let font_hex = CreateFontW(
                -15,
                0,
                0,
                0,
                700,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face_mono.as_ptr(),
            );
            let font_rgb = CreateFontW(-11, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face_ui.as_ptr());
            let cursor = LoadCursorW(0, IDC_CROSS);

            let mut pt = Point::default();
            GetCursorPos(&mut pt);

            let mut state = Box::new(State {
                vx,
                vy,
                vw,
                vh,
                snap_dc,
                snap_bmp,
                snap_old,
                snap_bits,
                loupe_dc,
                loupe_bmp,
                loupe_old,
                loupe_bits,
                font_hex,
                font_rgb,
                cursor,
                cur_x: (pt.x - vx).clamp(0, vw - 1),
                cur_y: (pt.y - vy).clamp(0, vh - 1),
                prev_loupe: None,
                picked: None,
            });

            let inst = GetModuleHandleW(null());
            let class_name = wide("KadrEyedropperWnd");
            let wc = WndClassExW {
                cb_size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0,
                lpfn_wnd_proc: wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: inst,
                h_icon: 0,
                h_cursor: cursor,
                hbr_background: 0,
                lpsz_menu_name: null(),
                lpsz_class_name: class_name.as_ptr(),
                h_icon_sm: 0,
            };
            let atom = RegisterClassExW(&wc);

            let title = wide("Kadr Pipeta");
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                vx,
                vy,
                vw,
                vh,
                0,
                0,
                inst,
                null(),
            );
            if hwnd != 0 {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut *state as *mut State as isize);
                SetForegroundWindow(hwnd);
                SetFocus(hwnd);
                SetCapture(hwnd);
                SetCursor(cursor);
                InvalidateRect(hwnd, null(), 0);

                let mut msg = Msg {
                    hwnd: 0,
                    message: 0,
                    wparam: 0,
                    lparam: 0,
                    time: 0,
                    pt: Point::default(),
                };
                while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            let picked = state.picked;
            if atom != 0 {
                let _ = UnregisterClassW(class_name.as_ptr(), inst);
            }
            if state.font_hex != 0 {
                DeleteObject(state.font_hex);
            }
            if state.font_rgb != 0 {
                DeleteObject(state.font_rgb);
            }
            SelectObject(state.loupe_dc, state.loupe_old);
            DeleteObject(state.loupe_bmp);
            DeleteDC(state.loupe_dc);
            SelectObject(state.snap_dc, state.snap_old);
            DeleteObject(state.snap_bmp);
            DeleteDC(state.snap_dc);

            picked
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn pick_screen_color() -> Option<[u8; 3]> {
        None
    }
}
