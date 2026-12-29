extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _XGC;
    pub type _XOC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn free(__ptr: *mut ::core::ffi::c_void);
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn numset_release(ns: *mut numset, n: ::core::ffi::c_int);
    fn numset_request(ns: *mut numset) -> ::core::ffi::c_int;
    static mut defaults: rp_defaults;
    static mut rp_mapped_window: list_head;
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_printf(b: *mut sbuf, fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn find_window_in_list(w: Window, list: *mut list_head) -> *mut rp_window;
    fn find_window_number(n: ::core::ffi::c_int) -> *mut rp_window;
    fn frames_screen(_: *mut rp_frame) -> *mut rp_screen;
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strtok_ws(s: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type XID = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type GC = *mut _XGC;
pub type XFontSet = *mut _XOC;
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
    pub min_aspect: C2RustUnnamed,
    pub max_aspect: C2RustUnnamed,
    pub base_width: ::core::ffi::c_int,
    pub base_height: ::core::ffi::c_int,
    pub win_gravity: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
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
pub struct rp_defaults {
    pub win_gravity: ::core::ffi::c_int,
    pub trans_gravity: ::core::ffi::c_int,
    pub maxsize_gravity: ::core::ffi::c_int,
    pub input_window_size: ::core::ffi::c_int,
    pub window_border_width: ::core::ffi::c_int,
    pub bar_x_padding: ::core::ffi::c_int,
    pub bar_y_padding: ::core::ffi::c_int,
    pub bar_location: ::core::ffi::c_int,
    pub bar_timeout: ::core::ffi::c_int,
    pub bar_border_width: ::core::ffi::c_int,
    pub bar_in_padding: ::core::ffi::c_int,
    pub frame_indicator_timeout: ::core::ffi::c_int,
    pub frame_resize_unit: ::core::ffi::c_int,
    pub padding_left: ::core::ffi::c_int,
    pub padding_right: ::core::ffi::c_int,
    pub padding_top: ::core::ffi::c_int,
    pub padding_bottom: ::core::ffi::c_int,
    pub font: XFontSet,
    pub font_string: *mut ::core::ffi::c_char,
    pub utf8_locale: ::core::ffi::c_int,
    pub fgcolor_string: *mut ::core::ffi::c_char,
    pub bgcolor_string: *mut ::core::ffi::c_char,
    pub fwcolor_string: *mut ::core::ffi::c_char,
    pub bwcolor_string: *mut ::core::ffi::c_char,
    pub wait_for_key_cursor: ::core::ffi::c_int,
    pub window_fmt: *mut ::core::ffi::c_char,
    pub info_fmt: *mut ::core::ffi::c_char,
    pub win_name: ::core::ffi::c_int,
    pub startup_message: ::core::ffi::c_int,
    pub window_list_style: ::core::ffi::c_int,
    pub warp: ::core::ffi::c_int,
    pub history_size: ::core::ffi::c_int,
    pub history_compaction: ::core::ffi::c_int,
    pub history_expansion: ::core::ffi::c_int,
    pub frame_selectors: *mut ::core::ffi::c_char,
    pub maxundos: ::core::ffi::c_int,
    pub top_kmap: *mut ::core::ffi::c_char,
    pub frame_fmt: *mut ::core::ffi::c_char,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EMPTY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub unsafe extern "C" fn frame_left(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return (*frame).x;
}
#[no_mangle]
pub unsafe extern "C" fn frame_top(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return (*frame).y;
}
#[no_mangle]
pub unsafe extern "C" fn frame_right(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return (*frame).x + (*frame).width;
}
#[no_mangle]
pub unsafe extern "C" fn frame_bottom(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return (*frame).y + (*frame).height;
}
#[no_mangle]
pub unsafe extern "C" fn frame_left_abs(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    let mut s: *mut rp_screen = frames_screen(frame);
    return (*s).left + (*frame).x;
}
#[no_mangle]
pub unsafe extern "C" fn frame_top_abs(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    let mut s: *mut rp_screen = frames_screen(frame);
    return (*s).top + (*frame).y;
}
#[no_mangle]
pub unsafe extern "C" fn frame_right_abs(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return frame_left_abs(frame) + (*frame).width;
}
#[no_mangle]
pub unsafe extern "C" fn frame_bottom_abs(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return frame_top_abs(frame) + (*frame).height;
}
#[no_mangle]
pub unsafe extern "C" fn frame_width(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return (*frame).width;
}
#[no_mangle]
pub unsafe extern "C" fn frame_height(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    return (*frame).height;
}
#[no_mangle]
pub unsafe extern "C" fn frame_resize_left(
    mut frame: *mut rp_frame,
    mut amount: ::core::ffi::c_int,
) {
    (*frame).x -= amount;
    (*frame).width += amount;
}
#[no_mangle]
pub unsafe extern "C" fn frame_resize_right(
    mut frame: *mut rp_frame,
    mut amount: ::core::ffi::c_int,
) {
    (*frame).width += amount;
}
#[no_mangle]
pub unsafe extern "C" fn frame_resize_up(mut frame: *mut rp_frame, mut amount: ::core::ffi::c_int) {
    (*frame).y -= amount;
    (*frame).height += amount;
}
#[no_mangle]
pub unsafe extern "C" fn frame_resize_down(
    mut frame: *mut rp_frame,
    mut amount: ::core::ffi::c_int,
) {
    (*frame).height += amount;
}
#[no_mangle]
pub unsafe extern "C" fn frame_move_left(mut frame: *mut rp_frame, mut amount: ::core::ffi::c_int) {
    (*frame).x -= amount;
}
#[no_mangle]
pub unsafe extern "C" fn frame_move_right(
    mut frame: *mut rp_frame,
    mut amount: ::core::ffi::c_int,
) {
    (*frame).x += amount;
}
#[no_mangle]
pub unsafe extern "C" fn frame_move_up(mut frame: *mut rp_frame, mut amount: ::core::ffi::c_int) {
    (*frame).y -= amount;
}
#[no_mangle]
pub unsafe extern "C" fn frame_move_down(mut frame: *mut rp_frame, mut amount: ::core::ffi::c_int) {
    (*frame).y += amount;
}
unsafe extern "C" fn init_frame(mut f: *mut rp_frame) {
    (*f).number = 0 as ::core::ffi::c_int;
    (*f).x = 0 as ::core::ffi::c_int;
    (*f).y = 0 as ::core::ffi::c_int;
    (*f).width = 0 as ::core::ffi::c_int;
    (*f).height = 0 as ::core::ffi::c_int;
    (*f).win_number = 0 as ::core::ffi::c_int;
    (*f).last_access = 0 as ::core::ffi::c_int;
    (*f).dedicated = 0 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn frame_new(mut s: *mut rp_screen) -> *mut rp_frame {
    let mut f: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    f = xmalloc(::core::mem::size_of::<rp_frame>() as size_t) as *mut rp_frame;
    init_frame(f);
    (*f).number = numset_request((*s).frames_numset);
    return f;
}
#[no_mangle]
pub unsafe extern "C" fn frame_free(mut s: *mut rp_screen, mut f: *mut rp_frame) {
    numset_release((*s).frames_numset, (*f).number);
    free(f as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn frame_copy(mut frame: *mut rp_frame) -> *mut rp_frame {
    let mut copy: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    copy = xmalloc(::core::mem::size_of::<rp_frame>() as size_t) as *mut rp_frame;
    (*copy).number = (*frame).number;
    (*copy).x = (*frame).x;
    (*copy).y = (*frame).y;
    (*copy).width = (*frame).width;
    (*copy).height = (*frame).height;
    (*copy).win_number = (*frame).win_number;
    (*copy).last_access = (*frame).last_access;
    return copy;
}
#[no_mangle]
pub unsafe extern "C" fn frame_dump(
    mut frame: *mut rp_frame,
    mut screen: *mut rp_screen,
) -> *mut ::core::ffi::c_char {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    win = find_window_number((*frame).win_number);
    s = sbuf_new(0 as size_t);
    sbuf_printf(
        s,
        b"(frame :number %d :x %d :y %d :width %d :height %d :screenw %d :screenh %d :window %ld :last-access %d :dedicated %d)\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*frame).number,
        (*frame).x,
        (*frame).y,
        (*frame).width,
        (*frame).height,
        (*screen).width,
        (*screen).height,
        if !win.is_null() { (*win).w } else { 0 as Window },
        (*frame).last_access,
        (*frame).dedicated,
    );
    tmp = sbuf_get(s);
    free(s as *mut ::core::ffi::c_void);
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn frame_read(
    mut str: *mut ::core::ffi::c_char,
    mut screen: *mut rp_screen,
) -> *mut rp_frame {
    let mut w: Window = 0 as Window;
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut f: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut d: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s_width: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut s_height: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    f = xmalloc(::core::mem::size_of::<rp_frame>() as size_t) as *mut rp_frame;
    init_frame(f);
    d = xstrdup(str);
    tmp = strtok_ws(d);
    if strcmp(tmp, b"(frame\0" as *const u8 as *const ::core::ffi::c_char) != 0 {
        free(d as *mut ::core::ffi::c_void);
        free(f as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<rp_frame>();
    }
    tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
    while !tmp.is_null() {
        if strcmp(tmp, b":number\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            (*f).number = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(tmp, b":x\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            (*f).x = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(tmp, b":y\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            (*f).y = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(tmp, b":width\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            (*f).width = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(tmp, b":height\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            (*f).height = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(
            tmp,
            b":screenw\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            s_width = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(
            tmp,
            b":screenh\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            s_height = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(tmp, b":window\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            w = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as Window;
        } else if strcmp(
            tmp,
            b":last-access\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            (*f).last_access = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            ) as ::core::ffi::c_int;
        } else if strcmp(
            tmp,
            b":dedicated\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            let mut dedicated: ::core::ffi::c_long = 0;
            tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
            dedicated = strtol(
                tmp,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                10 as ::core::ffi::c_int,
            );
            if dedicated <= 0 as ::core::ffi::c_long {
                (*f).dedicated = 0 as ::core::ffi::c_uint;
            } else {
                (*f).dedicated = 1 as ::core::ffi::c_uint;
            }
        } else {
            if strcmp(tmp, b")\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                break;
            }
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"frame.c\0" as *const u8 as *const ::core::ffi::c_char,
                284 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"Unknown slot %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                tmp,
            );
            fflush(stdout);
        }
        tmp = strtok_ws(::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    if !tmp.is_null() {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"frame.c\0" as *const u8 as *const ::core::ffi::c_char,
            289 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(b"Frame has trailing garbage\n\0" as *const u8 as *const ::core::ffi::c_char);
        fflush(stdout);
    }
    free(d as *mut ::core::ffi::c_void);
    if s_width > 0 as ::core::ffi::c_int {
        (*f).x = (*f).x * (*screen).width / s_width;
        (*f).width = (*f).width * (*screen).width / s_width;
    }
    if s_height > 0 as ::core::ffi::c_int {
        (*f).y = (*f).y * (*screen).height / s_height;
        (*f).height = (*f).height * (*screen).height / s_height;
    }
    if (*f).number <= 0 as ::core::ffi::c_int {
        (*f).number = 0 as ::core::ffi::c_int;
    }
    if (*f).x <= 0 as ::core::ffi::c_int {
        (*f).x = 0 as ::core::ffi::c_int;
    }
    if (*f).y <= 0 as ::core::ffi::c_int {
        (*f).y = 0 as ::core::ffi::c_int;
    }
    if (*f).width <= defaults.window_border_width * 2 as ::core::ffi::c_int {
        (*f).width =
            defaults.window_border_width * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    }
    if (*f).height <= defaults.window_border_width * 2 as ::core::ffi::c_int {
        (*f).height =
            defaults.window_border_width * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    }
    if (*f).last_access < 0 as ::core::ffi::c_int {
        (*f).last_access = 0 as ::core::ffi::c_int;
    }
    win = find_window_in_list(w, &raw mut rp_mapped_window);
    if !win.is_null() {
        (*f).win_number = (*win).number;
    } else {
        (*f).win_number = EMPTY;
    }
    return f;
}
