extern "C" {
    pub type _XGC;
    pub type _XDisplay;
    pub type _XOC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn XCreateGC(_: *mut Display, _: Drawable, _: ::core::ffi::c_ulong, _: *mut XGCValues) -> GC;
    fn XClearWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XFillRectangle(
        _: *mut Display,
        _: Drawable,
        _: GC,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XFreeGC(_: *mut Display, _: GC) -> ::core::ffi::c_int;
    fn XInstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XMapRaised(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XMoveResizeWindow(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XRaiseWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XSync(_: *mut Display, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XUninstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XUnmapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn alarm(__seconds: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    static mut defaults: rp_defaults;
    static mut rp_current_screen: *mut rp_screen;
    static mut rp_glob_screen: rp_global_screen;
    static mut dpy: *mut Display;
    static mut alarm_signalled: ::core::ffi::c_int;
    fn rp_draw_string(
        s: *mut rp_screen,
        d: Drawable,
        style: ::core::ffi::c_int,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        string: *mut ::core::ffi::c_char,
        length: ::core::ffi::c_int,
    );
    fn rp_text_width(
        s: *mut rp_screen,
        string: *mut ::core::ffi::c_char,
        count: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free(b: *mut sbuf);
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn get_window_list(
        fmt: *mut ::core::ffi::c_char,
        delim: *mut ::core::ffi::c_char,
        buffer: *mut sbuf,
        mark_start: *mut ::core::ffi::c_int,
        mark_end: *mut ::core::ffi::c_int,
    );
    fn current_window() -> *mut rp_window;
    fn get_group_list(
        delim: *mut ::core::ffi::c_char,
        buffer: *mut sbuf,
        mark_start: *mut ::core::ffi::c_int,
        mark_end: *mut ::core::ffi::c_int,
    );
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn xvsprintf(
        fmt: *mut ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> *mut ::core::ffi::c_char;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type XID = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Drawable = XID;
pub type Font = XID;
pub type Pixmap = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XGCValues {
    pub function: ::core::ffi::c_int,
    pub plane_mask: ::core::ffi::c_ulong,
    pub foreground: ::core::ffi::c_ulong,
    pub background: ::core::ffi::c_ulong,
    pub line_width: ::core::ffi::c_int,
    pub line_style: ::core::ffi::c_int,
    pub cap_style: ::core::ffi::c_int,
    pub join_style: ::core::ffi::c_int,
    pub fill_style: ::core::ffi::c_int,
    pub fill_rule: ::core::ffi::c_int,
    pub arc_mode: ::core::ffi::c_int,
    pub tile: Pixmap,
    pub stipple: Pixmap,
    pub ts_x_origin: ::core::ffi::c_int,
    pub ts_y_origin: ::core::ffi::c_int,
    pub font: Font,
    pub subwindow_mode: ::core::ffi::c_int,
    pub graphics_exposures: ::core::ffi::c_int,
    pub clip_x_origin: ::core::ffi::c_int,
    pub clip_y_origin: ::core::ffi::c_int,
    pub clip_mask: Pixmap,
    pub dash_offset: ::core::ffi::c_int,
    pub dashes: ::core::ffi::c_char,
}
pub type GC = *mut _XGC;
pub type Display = _XDisplay;
pub type XFontSet = *mut _XOC;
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
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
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
pub struct rp_global_screen {
    pub root: Window,
    pub fg_color: ::core::ffi::c_ulong,
    pub bg_color: ::core::ffi::c_ulong,
    pub fw_color: ::core::ffi::c_ulong,
    pub bw_color: ::core::ffi::c_ulong,
    pub numset: *mut numset,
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
pub const NorthWestGravity: ::core::ffi::c_int = 1;
pub const NorthGravity: ::core::ffi::c_int = 2;
pub const NorthEastGravity: ::core::ffi::c_int = 3;
pub const WestGravity: ::core::ffi::c_int = 4;
pub const CenterGravity: ::core::ffi::c_int = 5;
pub const EastGravity: ::core::ffi::c_int = 6;
pub const SouthWestGravity: ::core::ffi::c_int = 7;
pub const SouthGravity: ::core::ffi::c_int = 8;
pub const SouthEastGravity: ::core::ffi::c_int = 9;
pub const GCForeground: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 2 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STYLE_ROW: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STYLE_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STYLE_INVERSE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BAR_IS_HIDDEN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BAR_IS_WINDOW_LIST: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BAR_IS_GROUP_LIST: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BAR_IS_MESSAGE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
static mut last_msg: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
static mut last_mark_start: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut last_mark_end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn reset_alarm() {
    alarm(defaults.bar_timeout as ::core::ffi::c_uint);
    alarm_signalled = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn hide_bar(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    if (*s).bar_is_raised != 0 {
        (*s).bar_is_raised = 0 as ::core::ffi::c_int;
        XUnmapWindow(dpy, (*s).bar_window);
        if !current_window().is_null() {
            XUninstallColormap(dpy, (*s).def_cmap);
            XInstallColormap(dpy, (*current_window()).colormap);
        }
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn show_bar(
    mut s: *mut rp_screen,
    mut fmt: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if (*s).bar_is_raised == 0 {
        (*s).bar_is_raised = BAR_IS_WINDOW_LIST;
        XMapRaised(dpy, (*s).bar_window);
        update_window_names(s, fmt);
        if !current_window().is_null() {
            XUninstallColormap(dpy, (*current_window()).colormap);
        }
        XInstallColormap(dpy, (*s).def_cmap);
        reset_alarm();
        return 1 as ::core::ffi::c_int;
    }
    update_window_names(s, fmt);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn show_group_bar(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    if (*s).bar_is_raised == 0 {
        (*s).bar_is_raised = BAR_IS_GROUP_LIST;
        XMapRaised(dpy, (*s).bar_window);
        update_group_names(s);
        if !current_window().is_null() {
            XUninstallColormap(dpy, (*current_window()).colormap);
        }
        XInstallColormap(dpy, (*s).def_cmap);
        reset_alarm();
        return 1 as ::core::ffi::c_int;
    }
    update_group_names(s);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn bar_x(
    mut s: *mut rp_screen,
    mut width: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut x: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match defaults.bar_location {
        NorthWestGravity | WestGravity | SouthWestGravity => {
            x = (*s).left
                + (if defaults.bar_in_padding != 0 {
                    0 as ::core::ffi::c_int
                } else {
                    defaults.padding_left
                });
        }
        NorthGravity | CenterGravity | SouthGravity => {
            x = (*s).left
                + ((*s).width - width - defaults.bar_border_width * 2 as ::core::ffi::c_int)
                    / 2 as ::core::ffi::c_int
                - (if defaults.bar_in_padding != 0 {
                    0 as ::core::ffi::c_int
                } else {
                    defaults.padding_left
                });
        }
        NorthEastGravity | EastGravity | SouthEastGravity => {
            x = (*s).left + (*s).width
                - width
                - defaults.bar_border_width * 2 as ::core::ffi::c_int
                - (if defaults.bar_in_padding != 0 {
                    0 as ::core::ffi::c_int
                } else {
                    defaults.padding_right
                });
        }
        _ => {}
    }
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn bar_y(
    mut s: *mut rp_screen,
    mut height: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut y: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match defaults.bar_location {
        NorthEastGravity | NorthGravity | NorthWestGravity => {
            y = (*s).top
                + (if defaults.bar_in_padding != 0 {
                    0 as ::core::ffi::c_int
                } else {
                    defaults.padding_top
                });
        }
        EastGravity | CenterGravity | WestGravity => {
            y = (*s).top
                + ((*s).height - height - defaults.bar_border_width * 2 as ::core::ffi::c_int)
                    / 2 as ::core::ffi::c_int
                - (if defaults.bar_in_padding != 0 {
                    0 as ::core::ffi::c_int
                } else {
                    defaults.padding_top
                });
        }
        SouthEastGravity | SouthGravity | SouthWestGravity => {
            y = (*s).top
                + ((*s).height - height - defaults.bar_border_width * 2 as ::core::ffi::c_int)
                - (if defaults.bar_in_padding != 0 {
                    0 as ::core::ffi::c_int
                } else {
                    defaults.padding_top
                });
        }
        _ => {}
    }
    return y;
}
#[no_mangle]
pub unsafe extern "C" fn update_bar(mut s: *mut rp_screen) {
    if (*s).bar_is_raised == BAR_IS_WINDOW_LIST {
        update_window_names(s, defaults.window_fmt);
        return;
    }
    if (*s).bar_is_raised == BAR_IS_GROUP_LIST {
        update_group_names(s);
        return;
    }
    if (*s).bar_is_raised == BAR_IS_HIDDEN {
        return;
    }
    redraw_last_message();
}
#[no_mangle]
pub unsafe extern "C" fn update_window_names(
    mut s: *mut rp_screen,
    mut fmt: *mut ::core::ffi::c_char,
) {
    let mut bar_buffer: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut mark_start: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mark_end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut delimiter: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*s).bar_is_raised != BAR_IS_WINDOW_LIST {
        return;
    }
    delimiter = (if defaults.window_list_style == STYLE_ROW {
        b" \0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"\n\0" as *const u8 as *const ::core::ffi::c_char
    }) as *mut ::core::ffi::c_char;
    bar_buffer = sbuf_new(0 as size_t);
    get_window_list(
        fmt,
        delimiter,
        bar_buffer,
        &raw mut mark_start,
        &raw mut mark_end,
    );
    marked_message(sbuf_get(bar_buffer), mark_start, mark_end);
    sbuf_free(bar_buffer);
}
#[no_mangle]
pub unsafe extern "C" fn update_group_names(mut s: *mut rp_screen) {
    let mut bar_buffer: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut mark_start: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mark_end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut delimiter: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*s).bar_is_raised != BAR_IS_GROUP_LIST {
        return;
    }
    delimiter = (if defaults.window_list_style == STYLE_ROW {
        b" \0" as *const u8 as *const ::core::ffi::c_char
    } else {
        b"\n\0" as *const u8 as *const ::core::ffi::c_char
    }) as *mut ::core::ffi::c_char;
    bar_buffer = sbuf_new(0 as size_t);
    get_group_list(
        delimiter,
        bar_buffer,
        &raw mut mark_start,
        &raw mut mark_end,
    );
    marked_message_internal(sbuf_get(bar_buffer), mark_start, mark_end);
    sbuf_free(bar_buffer);
}
#[no_mangle]
pub unsafe extern "C" fn message(mut s: *mut ::core::ffi::c_char) {
    marked_message(s, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn marked_message_printf(
    mut mark_start: ::core::ffi::c_int,
    mut mark_end: ::core::ffi::c_int,
    mut fmt: *mut ::core::ffi::c_char,
    mut args: ...
) {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    buffer = xvsprintf(fmt, ap.as_va_list());
    marked_message(buffer, mark_start, mark_end);
    free(buffer as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn count_lines(
    mut msg: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    if len < 1 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < len {
        if *msg.offset(i as isize) as ::core::ffi::c_int == '\n' as i32 {
            ret += 1;
        }
        i += 1;
    }
    return ret;
}
unsafe extern "C" fn max_line_length(mut msg: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut s: *mut rp_screen = rp_current_screen;
    let mut i: size_t = 0;
    let mut start: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    start = 0 as size_t;
    i = 0 as size_t;
    while i <= strlen(msg) {
        if *msg.offset(i as isize) as ::core::ffi::c_int == '\n' as i32
            || *msg.offset(i as isize) as ::core::ffi::c_int == '\0' as i32
        {
            let mut current_width: ::core::ffi::c_int = 0;
            current_width = rp_text_width(
                s,
                msg.offset(start as isize),
                i.wrapping_sub(start) as ::core::ffi::c_int,
            );
            if current_width > ret {
                ret = current_width;
            }
            start = i.wrapping_add(1 as size_t);
        }
        i = i.wrapping_add(1);
    }
    return ret;
}
unsafe extern "C" fn pos_in_line(
    mut msg: *mut ::core::ffi::c_char,
    mut pos: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if pos <= 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    ret = 0 as ::core::ffi::c_int;
    i = pos - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        if *msg.offset(i as isize) as ::core::ffi::c_int == '\n' as i32 {
            break;
        }
        ret += 1;
        i -= 1;
    }
    return ret;
}
unsafe extern "C" fn line_beginning(
    mut msg: *mut ::core::ffi::c_char,
    mut pos: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    if pos <= 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    i = pos - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        if *msg.offset(i as isize) as ::core::ffi::c_int == '\n' as i32 {
            ret = i + 1 as ::core::ffi::c_int;
            break;
        } else {
            i -= 1;
        }
    }
    return ret;
}
unsafe extern "C" fn draw_partial_string(
    mut s: *mut rp_screen,
    mut msg: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
    mut x_offset: ::core::ffi::c_int,
    mut y_offset: ::core::ffi::c_int,
    mut style: ::core::ffi::c_int,
) {
    rp_draw_string(
        s,
        (*s).bar_window as Drawable,
        style,
        defaults.bar_x_padding + x_offset,
        defaults.bar_y_padding
            + (*(*s).xft_font).ascent
            + y_offset * ((*(*s).xft_font).ascent + (*(*s).xft_font).descent),
        msg,
        len + 1 as ::core::ffi::c_int,
    );
}
pub const REASON_NONE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const REASON_STYLE: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const REASON_NEWLINE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
unsafe extern "C" fn draw_string(
    mut s: *mut rp_screen,
    mut msg: *mut ::core::ffi::c_char,
    mut mark_start: ::core::ffi::c_int,
    mut mark_end: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut x_offset: ::core::ffi::c_int = 0;
    let mut y_offset: ::core::ffi::c_int = 0;
    let mut print_reason: ::core::ffi::c_int = REASON_NONE;
    let mut style: ::core::ffi::c_int = STYLE_NORMAL;
    let mut next_style: ::core::ffi::c_int = STYLE_NORMAL;
    let mut msg_len: ::core::ffi::c_int = 0;
    let mut part_len: ::core::ffi::c_int = 0;
    start = 0 as ::core::ffi::c_int;
    y_offset = 0 as ::core::ffi::c_int;
    x_offset = y_offset;
    msg_len = strlen(msg) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < msg_len {
        if mark_start != mark_end {
            if i == mark_start {
                next_style = STYLE_INVERSE;
                if i > start {
                    print_reason |= REASON_STYLE;
                }
            } else if i == mark_end {
                next_style = STYLE_NORMAL;
                if i > start {
                    print_reason |= REASON_STYLE;
                }
            }
        }
        if *msg.offset(i as isize) as ::core::ffi::c_int == '\n' as i32 {
            print_reason |= REASON_NEWLINE;
        }
        if print_reason != REASON_NONE {
            part_len = i
                - start
                - (if print_reason & REASON_NEWLINE != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                });
            draw_partial_string(
                s,
                msg.offset(start as isize),
                part_len,
                x_offset,
                y_offset,
                style,
            );
            if print_reason & REASON_NEWLINE != 0 {
                x_offset = 0 as ::core::ffi::c_int;
                y_offset += 1;
                start = i + 1 as ::core::ffi::c_int;
            } else {
                x_offset += rp_text_width(s, msg.offset(start as isize), part_len);
                start = i;
            }
            print_reason = REASON_NONE;
        }
        style = next_style;
        i += 1;
    }
    part_len = i - start - 1 as ::core::ffi::c_int;
    draw_partial_string(
        s,
        msg.offset(start as isize),
        part_len,
        x_offset,
        y_offset,
        style,
    );
    XSync(dpy, False);
}
unsafe extern "C" fn correct_mark(
    mut msg_len: ::core::ffi::c_int,
    mut mark_start: *mut ::core::ffi::c_int,
    mut mark_end: *mut ::core::ffi::c_int,
) {
    if *mark_start < 0 as ::core::ffi::c_int {
        *mark_start = 0 as ::core::ffi::c_int;
    }
    if *mark_end < 0 as ::core::ffi::c_int {
        *mark_end = 0 as ::core::ffi::c_int;
    }
    if *mark_start > msg_len {
        *mark_start = msg_len;
    }
    if *mark_end > msg_len {
        *mark_end = msg_len;
    }
    if *mark_start > *mark_end {
        let mut tmp: ::core::ffi::c_int = 0;
        tmp = *mark_start;
        *mark_start = *mark_end;
        *mark_end = tmp;
    }
}
unsafe extern "C" fn prepare_bar(
    mut s: *mut rp_screen,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) {
    width = if width < (*s).width {
        width
    } else {
        (*s).width
    };
    height = if height < (*s).height {
        height
    } else {
        (*s).height
    };
    XMoveResizeWindow(
        dpy,
        (*s).bar_window,
        bar_x(s, width),
        bar_y(s, height),
        width as ::core::ffi::c_uint,
        height as ::core::ffi::c_uint,
    );
    if (*s).bar_is_raised == 0 {
        (*s).bar_is_raised = BAR_IS_MESSAGE;
        XMapRaised(dpy, (*s).bar_window);
        if !current_window().is_null() {
            XUninstallColormap(dpy, (*current_window()).colormap);
        }
        XInstallColormap(dpy, (*s).def_cmap);
    }
    XRaiseWindow(dpy, (*s).bar_window);
    XClearWindow(dpy, (*s).bar_window);
    XSync(dpy, False);
}
unsafe extern "C" fn get_mark_box(
    mut msg: *mut ::core::ffi::c_char,
    mut mark_start: size_t,
    mut mark_end: size_t,
    mut x: *mut ::core::ffi::c_int,
    mut y: *mut ::core::ffi::c_int,
    mut width: *mut ::core::ffi::c_int,
    mut height: *mut ::core::ffi::c_int,
) {
    let mut s: *mut rp_screen = rp_current_screen;
    let mut start: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut mark_end_is_new_line: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut start_line: ::core::ffi::c_int = 0;
    let mut end_line: ::core::ffi::c_int = 0;
    let mut start_pos_in_line: ::core::ffi::c_int = 0;
    let mut end_pos_in_line: ::core::ffi::c_int = 0;
    let mut start_line_beginning: ::core::ffi::c_int = 0;
    let mut end_line_beginning: ::core::ffi::c_int = 0;
    if *msg.offset(mark_end.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int == '\n' as i32
        || mark_end == strlen(msg)
    {
        mark_end = mark_end.wrapping_sub(1);
        mark_end_is_new_line = 1 as ::core::ffi::c_int;
    }
    start_line = count_lines(msg, mark_start as ::core::ffi::c_int);
    end_line = count_lines(msg, mark_end as ::core::ffi::c_int);
    start_pos_in_line = pos_in_line(msg, mark_start as ::core::ffi::c_int);
    end_pos_in_line = pos_in_line(msg, mark_end as ::core::ffi::c_int);
    start_line_beginning = line_beginning(msg, mark_start as ::core::ffi::c_int);
    end_line_beginning = line_beginning(msg, mark_end as ::core::ffi::c_int);
    if mark_start == 0 as size_t || start_pos_in_line == 0 as ::core::ffi::c_int {
        start = 0 as ::core::ffi::c_int;
    } else {
        start = rp_text_width(
            s,
            msg.offset(start_line_beginning as isize) as *mut ::core::ffi::c_char,
            start_pos_in_line,
        ) + defaults.bar_x_padding;
    }
    end = rp_text_width(
        s,
        msg.offset(end_line_beginning as isize) as *mut ::core::ffi::c_char,
        end_pos_in_line,
    ) + defaults.bar_x_padding * 2 as ::core::ffi::c_int;
    if mark_end != strlen(msg) {
        end -= defaults.bar_x_padding;
    }
    if mark_end_is_new_line != 0 {
        *width = max_line_length(msg) + defaults.bar_x_padding * 2 as ::core::ffi::c_int;
    } else {
        *width = end - start;
    }
    *x = start;
    *y = (start_line - 1 as ::core::ffi::c_int)
        * ((*(*s).xft_font).ascent + (*(*s).xft_font).descent)
        + defaults.bar_y_padding;
    *height = (end_line - start_line + 1 as ::core::ffi::c_int)
        * ((*(*s).xft_font).ascent + (*(*s).xft_font).descent);
}
unsafe extern "C" fn draw_box(
    mut s: *mut rp_screen,
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) {
    let mut lgv: XGCValues = XGCValues {
        function: 0,
        plane_mask: 0,
        foreground: 0,
        background: 0,
        line_width: 0,
        line_style: 0,
        cap_style: 0,
        join_style: 0,
        fill_style: 0,
        fill_rule: 0,
        arc_mode: 0,
        tile: 0,
        stipple: 0,
        ts_x_origin: 0,
        ts_y_origin: 0,
        font: 0,
        subwindow_mode: 0,
        graphics_exposures: 0,
        clip_x_origin: 0,
        clip_y_origin: 0,
        clip_mask: 0,
        dash_offset: 0,
        dashes: 0,
    };
    let mut lgc: GC = ::core::ptr::null_mut::<_XGC>();
    let mut mask: ::core::ffi::c_ulong = 0;
    lgv.foreground = rp_glob_screen.fg_color;
    mask = GCForeground as ::core::ffi::c_ulong;
    lgc = XCreateGC(dpy, (*s).root as Drawable, mask, &raw mut lgv);
    XFillRectangle(
        dpy,
        (*s).bar_window as Drawable,
        lgc,
        x,
        y,
        width as ::core::ffi::c_uint,
        height as ::core::ffi::c_uint,
    );
    XFreeGC(dpy, lgc);
}
unsafe extern "C" fn draw_mark(
    mut s: *mut rp_screen,
    mut msg: *mut ::core::ffi::c_char,
    mut mark_start: ::core::ffi::c_int,
    mut mark_end: ::core::ffi::c_int,
) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int = 0;
    if mark_end == 0 as ::core::ffi::c_int || mark_start == mark_end {
        return;
    }
    get_mark_box(
        msg,
        mark_start as size_t,
        mark_end as size_t,
        &raw mut x,
        &raw mut y,
        &raw mut width,
        &raw mut height,
    );
    draw_box(s, x, y, width, height);
}
unsafe extern "C" fn update_last_message(
    mut msg: *mut ::core::ffi::c_char,
    mut mark_start: ::core::ffi::c_int,
    mut mark_end: ::core::ffi::c_int,
) {
    free(last_msg as *mut ::core::ffi::c_void);
    last_msg = xstrdup(msg);
    last_mark_start = mark_start;
    last_mark_end = mark_end;
}
#[no_mangle]
pub unsafe extern "C" fn marked_message(
    mut msg: *mut ::core::ffi::c_char,
    mut mark_start: ::core::ffi::c_int,
    mut mark_end: ::core::ffi::c_int,
) {
    reset_alarm();
    marked_message_internal(msg, mark_start, mark_end);
}
unsafe extern "C" fn marked_message_internal(
    mut msg: *mut ::core::ffi::c_char,
    mut mark_start: ::core::ffi::c_int,
    mut mark_end: ::core::ffi::c_int,
) {
    let mut s: *mut rp_screen = rp_current_screen;
    let mut num_lines: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int = 0;
    num_lines = count_lines(msg, strlen(msg) as ::core::ffi::c_int);
    width = defaults.bar_x_padding * 2 as ::core::ffi::c_int + max_line_length(msg);
    height = ((*(*s).xft_font).ascent + (*(*s).xft_font).descent) * num_lines
        + defaults.bar_y_padding * 2 as ::core::ffi::c_int;
    prepare_bar(s, width, height);
    correct_mark(
        strlen(msg) as ::core::ffi::c_int,
        &raw mut mark_start,
        &raw mut mark_end,
    );
    draw_mark(s, msg, mark_start, mark_end);
    draw_string(s, msg, mark_start, mark_end);
    update_last_message(msg, mark_start, mark_end);
}
#[no_mangle]
pub unsafe extern "C" fn redraw_last_message() {
    let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if last_msg.is_null() {
        return;
    }
    msg = xstrdup(last_msg);
    marked_message_internal(msg, last_mark_start, last_mark_end);
    free(msg as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn show_last_message() {
    redraw_last_message();
    reset_alarm();
}
#[no_mangle]
pub unsafe extern "C" fn free_bar() {
    free(last_msg as *mut ::core::ffi::c_void);
    last_msg = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
