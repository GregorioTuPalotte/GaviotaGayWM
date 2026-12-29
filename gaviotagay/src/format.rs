extern "C" {
    pub type _XGC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn wingravity_to_string(g: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    static mut rp_current_screen: *mut rp_screen;
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free(b: *mut sbuf);
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_copy(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_clear(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_printf_concat(
        b: *mut sbuf,
        fmt: *mut ::core::ffi::c_char,
        ...
    ) -> *mut ::core::ffi::c_char;
    fn window_name(win: *mut rp_window) -> *mut ::core::ffi::c_char;
    fn find_window_other(screen: *mut rp_screen) -> *mut rp_window;
    fn get_child_info(w: Window) -> *mut rp_child_info;
    fn current_window() -> *mut rp_window;
    fn xsprintf(fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
}
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
pub type size_t = usize;
pub type XID = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type GC = *mut _XGC;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct list_head {
    pub next: *mut list_head,
    pub prev: *mut list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct numset {
    pub numbers_taken: *mut ::core::ffi::c_int,
    pub num_taken: ::core::ffi::c_int,
    pub max_taken: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XSizeHints {
    pub flags: ::core::ffi::c_long,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub min_width: ::core::ffi::c_int,
    pub min_height: ::core::ffi::c_int,
    pub max_width: ::core::ffi::c_int,
    pub max_height: ::core::ffi::c_int,
    pub width_inc: ::core::ffi::c_int,
    pub height_inc: ::core::ffi::c_int,
    pub min_aspect: C2RustUnnamed_0,
    pub max_aspect: C2RustUnnamed_0,
    pub base_width: ::core::ffi::c_int,
    pub base_height: ::core::ffi::c_int,
    pub win_gravity: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
}
pub type FcCharSet = _FcCharSet;
pub type FcPattern = _FcPattern;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XRenderColor {
    pub red: ::core::ffi::c_ushort,
    pub green: ::core::ffi::c_ushort,
    pub blue: ::core::ffi::c_ushort,
    pub alpha: ::core::ffi::c_ushort,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XftFont {
    pub ascent: ::core::ffi::c_int,
    pub descent: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub max_advance_width: ::core::ffi::c_int,
    pub charset: *mut FcCharSet,
    pub pattern: *mut FcPattern,
}
pub type XftFont = _XftFont;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XftColor {
    pub pixel: ::core::ffi::c_ulong,
    pub color: XRenderColor,
}
pub type XftColor = _XftColor;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_window {
    pub scr: *mut rp_screen,
    pub w: Window,
    pub state: ::core::ffi::c_int,
    pub last_access: ::core::ffi::c_int,
    pub named: ::core::ffi::c_int,
    pub number: ::core::ffi::c_int,
    pub user_name: *mut ::core::ffi::c_char,
    pub wm_name: *mut ::core::ffi::c_char,
    pub res_name: *mut ::core::ffi::c_char,
    pub res_class: *mut ::core::ffi::c_char,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub border: ::core::ffi::c_int,
    pub hints: *mut XSizeHints,
    pub colormap: Colormap,
    pub transient: ::core::ffi::c_int,
    pub transient_for: Window,
    pub mouse_x: ::core::ffi::c_int,
    pub mouse_y: ::core::ffi::c_int,
    pub gravity: ::core::ffi::c_int,
    pub frame_number: ::core::ffi::c_int,
    pub intended_frame_number: ::core::ffi::c_int,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_screen {
    pub normal_gc: GC,
    pub inverse_gc: GC,
    pub root: Window,
    pub bar_window: Window,
    pub key_window: Window,
    pub input_window: Window,
    pub frame_window: Window,
    pub help_window: Window,
    pub bar_is_raised: ::core::ffi::c_int,
    pub screen_num: ::core::ffi::c_int,
    pub def_cmap: Colormap,
    pub rat: Cursor,
    pub number: ::core::ffi::c_int,
    pub xrandr: xrandr_info,
    pub left: ::core::ffi::c_int,
    pub top: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub display_string: *mut ::core::ffi::c_char,
    pub frames: list_head,
    pub frames_numset: *mut numset,
    pub current_frame: ::core::ffi::c_int,
    pub node: list_head,
    pub scratch_buffer: *mut sbuf,
    pub xft_font: *mut XftFont,
    pub xft_fg_color: XftColor,
    pub xft_bg_color: XftColor,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sbuf {
    pub data: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub maxsz: size_t,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xrandr_info {
    pub output: ::core::ffi::c_int,
    pub crtc: ::core::ffi::c_int,
    pub primary: ::core::ffi::c_int,
    pub name: *mut sbuf,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_frame {
    pub number: ::core::ffi::c_int,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub win_number: ::core::ffi::c_int,
    pub last_access: ::core::ffi::c_int,
    pub dedicated: ::core::ffi::c_uint,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_child_info {
    pub cmd: *mut ::core::ffi::c_char,
    pub pid: ::core::ffi::c_int,
    pub status: ::core::ffi::c_int,
    pub terminated: ::core::ffi::c_int,
    pub group: *mut rp_group,
    pub frame: *mut rp_frame,
    pub screen: *mut rp_screen,
    pub window_mapped: ::core::ffi::c_int,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_group {
    pub name: *mut ::core::ffi::c_char,
    pub number: ::core::ffi::c_int,
    pub last_access: ::core::ffi::c_int,
    pub mapped_windows: list_head,
    pub unmapped_windows: list_head,
    pub numset: *mut numset,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_window_elem {
    pub win: *mut rp_window,
    pub number: ::core::ffi::c_int,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fmt_item {
    pub fmt_char: ::core::ffi::c_char,
    pub fmt_fn: Option<unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()>,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PMaxSize: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 5 as ::core::ffi::c_int;
pub const PResizeInc: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 6 as ::core::ffi::c_int;
pub const EMPTY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub static mut fmt_items: [fmt_item; 19] = unsafe {
    [
        fmt_item {
            fmt_char: 'a' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_resname as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'g' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_gravity as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'h' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_height as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'H' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_incheight as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 'c' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_resclass as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 'f' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_framenum as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 'i' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_windowid as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 'l' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_lastaccess as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 'n' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_number as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'p' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_pid as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 's' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_status as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'S' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_screen as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 't' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_name as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'T' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_transient as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 'M' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_maxsize as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'w' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(fmt_width as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> ()),
        },
        fmt_item {
            fmt_char: 'W' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_incwidth as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 'x' as i32 as ::core::ffi::c_char,
            fmt_fn: Some(
                fmt_xrandrscreen as unsafe extern "C" fn(*mut rp_window_elem, *mut sbuf) -> (),
            ),
        },
        fmt_item {
            fmt_char: 0 as ::core::ffi::c_char,
            fmt_fn: None,
        },
    ]
};
unsafe extern "C" fn concat_width(
    mut buf: *mut sbuf,
    mut s: *mut ::core::ffi::c_char,
    mut width: ::core::ffi::c_int,
) {
    if width >= 0 as ::core::ffi::c_int {
        let mut s1: *mut ::core::ffi::c_char = xsprintf(
            b"%%.%ds\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            width,
        );
        let mut s2: *mut ::core::ffi::c_char = xsprintf(s1, s);
        sbuf_concat(buf, s2);
        free(s1 as *mut ::core::ffi::c_void);
        free(s2 as *mut ::core::ffi::c_void);
    } else {
        sbuf_concat(buf, s);
    };
}
#[no_mangle]
pub unsafe extern "C" fn format_string(
    mut fmt: *mut ::core::ffi::c_char,
    mut win_elem: *mut rp_window_elem,
    mut buffer: *mut sbuf,
) {
    let mut state: ::core::ffi::c_int = STATE_READ;
    let mut dbuf: [::core::ffi::c_char; 10] = [0; 10];
    let mut width: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut retbuf: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut fip: ::core::ffi::c_int = 0;
    let mut found: ::core::ffi::c_int = 0;
    retbuf = sbuf_new(0 as size_t);
    while *fmt != 0 {
        if *fmt as ::core::ffi::c_int == '%' as i32 && state == STATE_READ {
            state = STATE_ESCAPE;
        } else if (state == STATE_ESCAPE || state == STATE_NUMBER)
            && *(*__ctype_b_loc()).offset(*fmt as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
        {
            if state == STATE_ESCAPE {
                width = 0 as ::core::ffi::c_int;
            }
            width *= 10 as ::core::ffi::c_int;
            width += *fmt as ::core::ffi::c_int - '0' as i32;
            state = STATE_NUMBER;
        } else {
            found = 0 as ::core::ffi::c_int;
            if state == STATE_ESCAPE || state == STATE_NUMBER {
                if *fmt as ::core::ffi::c_int == '%' as i32 {
                    sbuf_concat(buffer, b"%\0" as *const u8 as *const ::core::ffi::c_char);
                } else {
                    fip = 0 as ::core::ffi::c_int;
                    while fmt_items[fip as usize].fmt_char != 0 {
                        if fmt_items[fip as usize].fmt_char as ::core::ffi::c_int
                            == *fmt as ::core::ffi::c_int
                        {
                            sbuf_clear(retbuf);
                            fmt_items[fip as usize]
                                .fmt_fn
                                .expect("non-null function pointer")(
                                win_elem, retbuf
                            );
                            concat_width(buffer, sbuf_get(retbuf), width);
                            found = 1 as ::core::ffi::c_int;
                            break;
                        } else {
                            fip += 1;
                        }
                    }
                    if found == 0 {
                        sbuf_printf_concat(
                            buffer,
                            b"%%%c\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            *fmt as ::core::ffi::c_int,
                        );
                        break;
                    }
                }
                state = STATE_READ;
                width = -(1 as ::core::ffi::c_int);
            } else {
                dbuf[0 as ::core::ffi::c_int as usize] = *fmt;
                dbuf[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
                sbuf_concat(buffer, &raw mut dbuf as *mut ::core::ffi::c_char);
            }
        }
        fmt = fmt.offset(1);
    }
    sbuf_free(retbuf);
}
pub const STATE_READ: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STATE_NUMBER: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STATE_ESCAPE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn fmt_framenum(mut win_elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    if (*(*win_elem).win).frame_number != EMPTY {
        sbuf_printf_concat(
            buf,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*(*win_elem).win).frame_number,
        );
    } else {
        sbuf_copy(buf, b" \0" as *const u8 as *const ::core::ffi::c_char);
    };
}
unsafe extern "C" fn fmt_lastaccess(mut win_elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*(*win_elem).win).last_access,
    );
}
unsafe extern "C" fn fmt_name(mut win_elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_copy(buf, window_name((*win_elem).win));
}
unsafe extern "C" fn fmt_number(mut win_elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*win_elem).number,
    );
}
unsafe extern "C" fn fmt_resname(mut win_elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    if !(*(*win_elem).win).res_name.is_null() {
        sbuf_copy(buf, (*(*win_elem).win).res_name);
    } else {
        sbuf_copy(buf, b"None\0" as *const u8 as *const ::core::ffi::c_char);
    };
}
unsafe extern "C" fn fmt_resclass(mut win_elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    if !(*(*win_elem).win).res_class.is_null() {
        sbuf_copy(buf, (*(*win_elem).win).res_class);
    } else {
        sbuf_copy(buf, b"None\0" as *const u8 as *const ::core::ffi::c_char);
    };
}
unsafe extern "C" fn fmt_status(mut win_elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    let mut other_window: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    other_window = find_window_other(rp_current_screen);
    if (*win_elem).win == other_window {
        sbuf_copy(buf, b"+\0" as *const u8 as *const ::core::ffi::c_char);
    } else if (*win_elem).win == current_window() {
        sbuf_copy(buf, b"*\0" as *const u8 as *const ::core::ffi::c_char);
    } else {
        sbuf_copy(buf, b"-\0" as *const u8 as *const ::core::ffi::c_char);
    };
}
unsafe extern "C" fn fmt_windowid(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_printf_concat(
        buf,
        b"%ld\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*(*elem).win).w,
    );
}
unsafe extern "C" fn fmt_height(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*(*elem).win).height,
    );
}
unsafe extern "C" fn fmt_width(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*(*elem).win).width,
    );
}
unsafe extern "C" fn fmt_incheight(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    let mut height: ::core::ffi::c_int = 0;
    height = (*(*elem).win).height;
    if (*(*(*elem).win).hints).flags & PResizeInc != 0 {
        height /= (*(*(*elem).win).hints).height_inc;
    }
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        height,
    );
}
unsafe extern "C" fn fmt_incwidth(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    let mut width: ::core::ffi::c_int = 0;
    width = (*(*elem).win).width;
    if (*(*(*elem).win).hints).flags & PResizeInc != 0 {
        width /= (*(*(*elem).win).hints).width_inc;
    }
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        width,
    );
}
unsafe extern "C" fn fmt_gravity(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_copy(buf, wingravity_to_string((*(*elem).win).gravity));
}
unsafe extern "C" fn fmt_screen(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*(*(*elem).win).scr).screen_num,
    );
}
unsafe extern "C" fn fmt_xrandrscreen(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    sbuf_printf_concat(
        buf,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*(*(*elem).win).scr).xrandr.output,
    );
}
unsafe extern "C" fn fmt_transient(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    if (*(*elem).win).transient != 0 {
        sbuf_concat(
            buf,
            b"Transient\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn fmt_maxsize(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    if (*(*(*elem).win).hints).flags & PMaxSize != 0 {
        sbuf_concat(buf, b"Maxsize\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
unsafe extern "C" fn fmt_pid(mut elem: *mut rp_window_elem, mut buf: *mut sbuf) {
    let mut info: *mut rp_child_info = ::core::ptr::null_mut::<rp_child_info>();
    info = get_child_info((*(*elem).win).w);
    if !info.is_null() {
        sbuf_printf_concat(
            buf,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*info).pid,
        );
    } else {
        sbuf_concat(buf, b"?\0" as *const u8 as *const ::core::ffi::c_char);
    };
}
