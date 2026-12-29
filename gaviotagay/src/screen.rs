extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _XGC;
    pub type _XDisplay;
    pub type _XPrivate;
    pub type _XrmHashBucketRec;
    pub type _XOC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn free(__ptr: *mut ::core::ffi::c_void);
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn XCreateFontCursor(_: *mut Display, _: ::core::ffi::c_uint) -> Cursor;
    fn XCreateGC(_: *mut Display, _: Drawable, _: ::core::ffi::c_ulong, _: *mut XGCValues) -> GC;
    fn XCreateSimpleWindow(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_ulong,
        _: ::core::ffi::c_ulong,
    ) -> Window;
    fn XChangeProperty(
        _: *mut Display,
        _: Window,
        _: Atom,
        _: Atom,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: *const ::core::ffi::c_uchar,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XDeleteProperty(_: *mut Display, _: Window, _: Atom) -> ::core::ffi::c_int;
    fn XDestroyWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XFreeColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XFreeCursor(_: *mut Display, _: Cursor) -> ::core::ffi::c_int;
    fn XFreeGC(_: *mut Display, _: GC) -> ::core::ffi::c_int;
    fn XMapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XMoveResizeWindow(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XSelectInput(_: *mut Display, _: Window, _: ::core::ffi::c_long) -> ::core::ffi::c_int;
    fn XSync(_: *mut Display, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XUnmapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn list_size(list: *mut list_head) -> ::core::ffi::c_int;
    fn list_splice(list: *mut list_head, head: *mut list_head);
    fn list_del(entry: *mut list_head);
    fn list_add_tail(new: *mut list_head, head: *mut list_head);
    fn list_add(new: *mut list_head, head: *mut list_head);
    fn list_sort(
        priv_0: *mut ::core::ffi::c_void,
        head: *mut list_head,
        cmp: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut list_head,
                *mut list_head,
            ) -> ::core::ffi::c_int,
        >,
    );
    fn numset_new() -> *mut numset;
    fn numset_free(ns: *mut numset);
    fn numset_release(ns: *mut numset, n: ::core::ffi::c_int);
    fn numset_request(ns: *mut numset) -> ::core::ffi::c_int;
    fn XftColorAllocName(
        dpy_0: *mut Display,
        visual: *const Visual,
        cmap: Colormap,
        name: *const ::core::ffi::c_char,
        result: *mut XftColor,
    ) -> ::core::ffi::c_int;
    fn XftColorFree(dpy_0: *mut Display, visual: *mut Visual, cmap: Colormap, color: *mut XftColor);
    fn XftFontOpenName(
        dpy_0: *mut Display,
        screen: ::core::ffi::c_int,
        name: *const ::core::ffi::c_char,
    ) -> *mut XftFont;
    fn XftFontClose(dpy_0: *mut Display, pub_0: *mut XftFont);
    static mut rp_have_xrandr: ::core::ffi::c_int;
    static mut defaults: rp_defaults;
    static mut rp_screens: list_head;
    static mut rp_current_screen: *mut rp_screen;
    static mut rp_glob_screen: rp_global_screen;
    static mut dpy: *mut Display;
    static mut xa_utf8_string: Atom;
    static mut _net_wm_pid: Atom;
    static mut _net_supported: Atom;
    static mut _net_wm_name: Atom;
    fn set_window_focus(window: Window);
    static mut rp_frame_numset: *mut numset;
    fn hide_window(win: *mut rp_window);
    fn hide_screen_windows(s: *mut rp_screen);
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free_struct(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_printf(b: *mut sbuf, fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn sbuf_printf_concat(
        b: *mut sbuf,
        fmt: *mut ::core::ffi::c_char,
        ...
    ) -> *mut ::core::ffi::c_char;
    fn change_windows_screen(s: *mut rp_screen, new_screen: *mut rp_screen);
    fn maximize_all_windows_in_frame(frame: *mut rp_frame);
    fn current_window() -> *mut rp_window;
    fn init_frame_list(screen: *mut rp_screen);
    fn set_active_frame(frame: *mut rp_frame, force_indicator: ::core::ffi::c_int);
    fn frame_free(s: *mut rp_screen, f: *mut rp_frame);
    fn frame_copy(frame: *mut rp_frame) -> *mut rp_frame;
    fn xrandr_query_screen(screen_count_0: *mut ::core::ffi::c_int) -> *mut ::core::ffi::c_int;
    fn xrandr_is_primary(screen: *mut rp_screen) -> ::core::ffi::c_int;
    fn xrandr_fill_screen(rr_output: ::core::ffi::c_int, screen: *mut rp_screen);
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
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
pub type Atom = ::core::ffi::c_ulong;
pub type VisualID = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Drawable = XID;
pub type Font = XID;
pub type Pixmap = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type XPointer = *mut ::core::ffi::c_char;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XExtData {
    pub number: ::core::ffi::c_int,
    pub next: *mut _XExtData,
    pub free_private: Option<unsafe extern "C" fn(*mut _XExtData) -> ::core::ffi::c_int>,
    pub private_data: XPointer,
}
pub type XExtData = _XExtData;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Visual {
    pub ext_data: *mut XExtData,
    pub visualid: VisualID,
    pub class: ::core::ffi::c_int,
    pub red_mask: ::core::ffi::c_ulong,
    pub green_mask: ::core::ffi::c_ulong,
    pub blue_mask: ::core::ffi::c_ulong,
    pub bits_per_rgb: ::core::ffi::c_int,
    pub map_entries: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Depth {
    pub depth: ::core::ffi::c_int,
    pub nvisuals: ::core::ffi::c_int,
    pub visuals: *mut Visual,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Screen {
    pub ext_data: *mut XExtData,
    pub display: *mut _XDisplay,
    pub root: Window,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub mwidth: ::core::ffi::c_int,
    pub mheight: ::core::ffi::c_int,
    pub ndepths: ::core::ffi::c_int,
    pub depths: *mut Depth,
    pub root_depth: ::core::ffi::c_int,
    pub root_visual: *mut Visual,
    pub default_gc: GC,
    pub cmap: Colormap,
    pub white_pixel: ::core::ffi::c_ulong,
    pub black_pixel: ::core::ffi::c_ulong,
    pub max_maps: ::core::ffi::c_int,
    pub min_maps: ::core::ffi::c_int,
    pub backing_store: ::core::ffi::c_int,
    pub save_unders: ::core::ffi::c_int,
    pub root_input_mask: ::core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ScreenFormat {
    pub ext_data: *mut XExtData,
    pub depth: ::core::ffi::c_int,
    pub bits_per_pixel: ::core::ffi::c_int,
    pub scanline_pad: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XWindowAttributes {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub border_width: ::core::ffi::c_int,
    pub depth: ::core::ffi::c_int,
    pub visual: *mut Visual,
    pub root: Window,
    pub class: ::core::ffi::c_int,
    pub bit_gravity: ::core::ffi::c_int,
    pub win_gravity: ::core::ffi::c_int,
    pub backing_store: ::core::ffi::c_int,
    pub backing_planes: ::core::ffi::c_ulong,
    pub backing_pixel: ::core::ffi::c_ulong,
    pub save_under: ::core::ffi::c_int,
    pub colormap: Colormap,
    pub map_installed: ::core::ffi::c_int,
    pub map_state: ::core::ffi::c_int,
    pub all_event_masks: ::core::ffi::c_long,
    pub your_event_mask: ::core::ffi::c_long,
    pub do_not_propagate_mask: ::core::ffi::c_long,
    pub override_redirect: ::core::ffi::c_int,
    pub screen: *mut Screen,
}
pub type Display = _XDisplay;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub ext_data: *mut XExtData,
    pub private1: *mut _XPrivate,
    pub fd: ::core::ffi::c_int,
    pub private2: ::core::ffi::c_int,
    pub proto_major_version: ::core::ffi::c_int,
    pub proto_minor_version: ::core::ffi::c_int,
    pub vendor: *mut ::core::ffi::c_char,
    pub private3: XID,
    pub private4: XID,
    pub private5: XID,
    pub private6: ::core::ffi::c_int,
    pub resource_alloc: Option<unsafe extern "C" fn(*mut _XDisplay) -> XID>,
    pub byte_order: ::core::ffi::c_int,
    pub bitmap_unit: ::core::ffi::c_int,
    pub bitmap_pad: ::core::ffi::c_int,
    pub bitmap_bit_order: ::core::ffi::c_int,
    pub nformats: ::core::ffi::c_int,
    pub pixmap_format: *mut ScreenFormat,
    pub private8: ::core::ffi::c_int,
    pub release: ::core::ffi::c_int,
    pub private9: *mut _XPrivate,
    pub private10: *mut _XPrivate,
    pub qlen: ::core::ffi::c_int,
    pub last_request_read: ::core::ffi::c_ulong,
    pub request: ::core::ffi::c_ulong,
    pub private11: XPointer,
    pub private12: XPointer,
    pub private13: XPointer,
    pub private14: XPointer,
    pub max_request_size: ::core::ffi::c_uint,
    pub db: *mut _XrmHashBucketRec,
    pub private15: Option<unsafe extern "C" fn(*mut _XDisplay) -> ::core::ffi::c_int>,
    pub display_name: *mut ::core::ffi::c_char,
    pub default_screen: ::core::ffi::c_int,
    pub nscreens: ::core::ffi::c_int,
    pub screens: *mut Screen,
    pub motion_buffer: ::core::ffi::c_ulong,
    pub private16: ::core::ffi::c_ulong,
    pub min_keycode: ::core::ffi::c_int,
    pub max_keycode: ::core::ffi::c_int,
    pub private17: XPointer,
    pub private18: XPointer,
    pub private19: ::core::ffi::c_int,
    pub xdefaults: *mut ::core::ffi::c_char,
}
pub type _XPrivDisplay = *mut C2RustUnnamed;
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
pub const KeyPressMask: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 0 as ::core::ffi::c_int;
pub const KeyReleaseMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 1 as ::core::ffi::c_int;
pub const StructureNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 17 as ::core::ffi::c_int;
pub const SubstructureNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 19 as ::core::ffi::c_int;
pub const SubstructureRedirectMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 20 as ::core::ffi::c_int;
pub const PropertyChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 22 as ::core::ffi::c_int;
pub const ColormapChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 23 as ::core::ffi::c_int;
pub const PropModeReplace: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GXcopy: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const IncludeInferiors: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GCFunction: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 0 as ::core::ffi::c_int;
pub const GCForeground: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 2 as ::core::ffi::c_int;
pub const GCBackground: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 3 as ::core::ffi::c_int;
pub const GCLineWidth: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 4 as ::core::ffi::c_int;
pub const GCSubwindowMode: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 15 as ::core::ffi::c_int;
pub const XA_ATOM: Atom = 4 as ::core::ffi::c_int as Atom;
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const DEFAULT_XFT_FONT: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"Mono-11\0") };
pub const XC_icon: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn screen_width(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    return (*s).width - defaults.padding_right - defaults.padding_left;
}
#[no_mangle]
pub unsafe extern "C" fn screen_height(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    return (*s).height - defaults.padding_bottom - defaults.padding_top;
}
#[no_mangle]
pub unsafe extern "C" fn screen_left(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    return (*s).left + defaults.padding_left;
}
#[no_mangle]
pub unsafe extern "C" fn screen_right(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    return screen_left(s) + screen_width(s);
}
#[no_mangle]
pub unsafe extern "C" fn screen_top(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    return (*s).top + defaults.padding_top;
}
#[no_mangle]
pub unsafe extern "C" fn screen_bottom(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    return screen_top(s) + screen_height(s);
}
#[no_mangle]
pub unsafe extern "C" fn screen_copy_frameset(mut s: *mut rp_screen) -> *mut list_head {
    let mut head: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    head = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*head).next = head;
    (*head).prev = head;
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        list_add_tail(
            &raw mut (*(frame_copy as unsafe extern "C" fn(*mut rp_frame) -> *mut rp_frame)(cur))
                .node,
            head,
        );
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    return head;
}
#[no_mangle]
pub unsafe extern "C" fn screen_restore_frameset(mut s: *mut rp_screen, mut head: *mut list_head) {
    frameset_free(&raw mut (*s).frames);
    (*s).frames.next = &raw mut (*s).frames;
    (*s).frames.prev = &raw mut (*s).frames;
    list_splice(head, &raw mut (*s).frames);
}
#[no_mangle]
pub unsafe extern "C" fn screen_free_nums(mut s: *mut rp_screen) {
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        numset_release((*s).frames_numset, (*cur).number);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
}
#[no_mangle]
pub unsafe extern "C" fn frameset_free(mut head: *mut list_head) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = (*head).next;
    frame = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    tmp = (*iter).next;
    while iter != head {
        free(frame as *mut ::core::ffi::c_void);
        iter = tmp;
        frame = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        tmp = (*iter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn screen_get_frame(
    mut s: *mut rp_screen,
    mut frame_num: ::core::ffi::c_int,
) -> *mut rp_frame {
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        if (*cur).number == frame_num {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
#[no_mangle]
pub unsafe extern "C" fn screen_find_frame_by_frame(
    mut s: *mut rp_screen,
    mut f: *mut rp_frame,
) -> *mut rp_frame {
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        if cur == f {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
#[no_mangle]
pub unsafe extern "C" fn find_screen(mut w: Window) -> *mut rp_screen {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if (*cur).root == w {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_screen>();
}
#[no_mangle]
pub unsafe extern "C" fn find_screen_by_attr(mut attr: XWindowAttributes) -> *mut rp_screen {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if attr.x >= (*cur).left
            && attr.x <= (*cur).left + (*cur).width
            && attr.y >= (*cur).top
            && attr.y <= (*cur).top + (*cur).height
        {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_screen>();
}
#[no_mangle]
pub unsafe extern "C" fn is_a_root_window(mut w: ::core::ffi::c_uint) -> ::core::ffi::c_int {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if (*cur).root == w as Window {
            return 1 as ::core::ffi::c_int;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn screen_number(mut number: ::core::ffi::c_int) -> *mut rp_screen {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if (*cur).number == number {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_screen>();
}
unsafe extern "C" fn screen_cmp(
    mut priv_0: *mut ::core::ffi::c_void,
    mut a: *mut list_head,
    mut b: *mut list_head,
) -> ::core::ffi::c_int {
    let mut sc_a: *mut rp_screen = ({
        let mut __mptr: *const list_head = a;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    });
    let mut sc_b: *mut rp_screen = ({
        let mut __mptr: *const list_head = b;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    });
    if (*sc_a).left < (*sc_b).left {
        return -(1 as ::core::ffi::c_int);
    }
    if (*sc_a).left > (*sc_b).left {
        return 1 as ::core::ffi::c_int;
    }
    if (*sc_a).top > (*sc_b).top {
        return -(1 as ::core::ffi::c_int);
    }
    if (*sc_a).top < (*sc_b).top {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn screen_sort() {
    return list_sort(
        NULL,
        &raw mut rp_screens,
        Some(
            screen_cmp
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut list_head,
                    *mut list_head,
                ) -> ::core::ffi::c_int,
        ),
    );
}
unsafe extern "C" fn screen_set_numbers() {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        (*cur).number = numset_request(rp_glob_screen.numset);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
}
unsafe extern "C" fn screen_select_primary() {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    if &raw mut (*cur).node == &raw mut rp_screens {
        cur = ::core::ptr::null_mut::<rp_screen>();
    }
    if rp_current_screen.is_null() {
        rp_current_screen = cur;
    }
    if rp_have_xrandr == 0 {
        return;
    }
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if xrandr_is_primary(cur) != 0 {
            rp_current_screen = cur;
            break;
        } else {
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
    }
}
unsafe extern "C" fn init_global_screen(mut s: *mut rp_global_screen) {
    let mut screen_num: ::core::ffi::c_int = 0;
    screen_num = (*(dpy as _XPrivDisplay)).default_screen;
    (*s).root = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset(screen_num as isize))
    .root;
    (*s).numset = numset_new();
    (*s).fg_color = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset(screen_num as isize))
    .black_pixel;
    (*s).bg_color = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset(screen_num as isize))
    .white_pixel;
    (*s).fw_color = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset(screen_num as isize))
    .black_pixel;
    (*s).bw_color = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset(screen_num as isize))
    .black_pixel;
}
#[no_mangle]
pub unsafe extern "C" fn init_screens() {
    let mut i: ::core::ffi::c_int = 0;
    let mut screen_count_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut rr_outputs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if rp_have_xrandr != 0 {
        rr_outputs = xrandr_query_screen(&raw mut screen_count_0);
    } else {
        screen_count_0 = (*(dpy as _XPrivDisplay)).nscreens;
    }
    rp_frame_numset = numset_new();
    init_global_screen(&raw mut rp_glob_screen);
    i = 0 as ::core::ffi::c_int;
    while i < screen_count_0 {
        screen = xmalloc(::core::mem::size_of::<rp_screen>() as size_t) as *mut rp_screen;
        list_add(&raw mut (*screen).node, &raw mut rp_screens);
        if rp_have_xrandr != 0 {
            xrandr_fill_screen(*rr_outputs.offset(i as isize), screen);
        }
        init_screen(screen);
        i += 1;
    }
    screen_sort();
    screen_set_numbers();
    screen_select_primary();
    free(rr_outputs as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn init_rat_cursor(mut s: *mut rp_screen) {
    (*s).rat = XCreateFontCursor(dpy, XC_icon as ::core::ffi::c_uint);
}
unsafe extern "C" fn init_screen(mut s: *mut rp_screen) {
    let mut gcv: XGCValues = XGCValues {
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
    let mut buf: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut colon: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut screen_num: ::core::ffi::c_int = 0;
    screen_num = (*(dpy as _XPrivDisplay)).default_screen;
    if rp_have_xrandr == 0 {
        (*s).left = 0 as ::core::ffi::c_int;
        (*s).top = 0 as ::core::ffi::c_int;
        (*s).width = (*(*(dpy as _XPrivDisplay))
            .screens
            .offset(screen_num as isize))
        .width;
        (*s).height = (*(*(dpy as _XPrivDisplay))
            .screens
            .offset(screen_num as isize))
        .height;
    }
    XSelectInput(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset(screen_num as isize))
        .root,
        PropertyChangeMask
            | ColormapChangeMask
            | SubstructureRedirectMask
            | SubstructureNotifyMask
            | StructureNotifyMask,
    );
    XSync(dpy, False);
    (*s).frames_numset = rp_frame_numset;
    (*s).scratch_buffer = ::core::ptr::null_mut::<sbuf>();
    buf = sbuf_new(0 as size_t);
    sbuf_printf(
        buf,
        b"DISPLAY=%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (*(dpy as _XPrivDisplay)).display_name,
    );
    colon = strrchr(sbuf_get(buf), ':' as i32);
    if !colon.is_null() {
        let mut dot: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        dot = strrchr(sbuf_get(buf), '.' as i32);
        if dot.is_null() || dot < colon {
            sbuf_printf_concat(
                buf,
                b".%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                screen_num,
            );
        }
    }
    (*s).display_string = sbuf_free_struct(buf);
    (*s).root = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset(screen_num as isize))
    .root;
    (*s).screen_num = screen_num;
    (*s).def_cmap = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset(screen_num as isize))
    .cmap;
    init_rat_cursor(s);
    gcv.foreground = rp_glob_screen.fg_color;
    gcv.background = rp_glob_screen.bg_color;
    gcv.function = GXcopy;
    gcv.line_width = 1 as ::core::ffi::c_int;
    gcv.subwindow_mode = IncludeInferiors;
    (*s).normal_gc = XCreateGC(
        dpy,
        (*s).root as Drawable,
        (GCForeground | GCBackground | GCFunction | GCLineWidth | GCSubwindowMode)
            as ::core::ffi::c_ulong,
        &raw mut gcv,
    );
    gcv.foreground = rp_glob_screen.bg_color;
    gcv.background = rp_glob_screen.fg_color;
    (*s).inverse_gc = XCreateGC(
        dpy,
        (*s).root as Drawable,
        (GCForeground | GCBackground | GCFunction | GCLineWidth | GCSubwindowMode)
            as ::core::ffi::c_ulong,
        &raw mut gcv,
    );
    (*s).bar_is_raised = 0 as ::core::ffi::c_int;
    (*s).bar_window = XCreateSimpleWindow(
        dpy,
        (*s).root,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
        defaults.bar_border_width as ::core::ffi::c_uint,
        rp_glob_screen.fg_color,
        rp_glob_screen.bg_color,
    );
    (*s).key_window = XCreateSimpleWindow(
        dpy,
        (*s).root,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset(screen_num as isize))
        .white_pixel,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset(screen_num as isize))
        .black_pixel,
    );
    XSelectInput(dpy, (*s).key_window, KeyPressMask | KeyReleaseMask);
    (*s).input_window = XCreateSimpleWindow(
        dpy,
        (*s).root,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
        defaults.bar_border_width as ::core::ffi::c_uint,
        rp_glob_screen.fg_color,
        rp_glob_screen.bg_color,
    );
    XSelectInput(dpy, (*s).input_window, KeyPressMask | KeyReleaseMask);
    (*s).frame_window = XCreateSimpleWindow(
        dpy,
        (*s).root,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
        defaults.bar_border_width as ::core::ffi::c_uint,
        rp_glob_screen.fg_color,
        rp_glob_screen.bg_color,
    );
    (*s).help_window = XCreateSimpleWindow(
        dpy,
        (*s).root,
        (*s).left,
        (*s).top,
        (*s).width as ::core::ffi::c_uint,
        (*s).height as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        rp_glob_screen.fg_color,
        rp_glob_screen.bg_color,
    );
    XSelectInput(dpy, (*s).help_window, KeyPressMask);
    activate_screen(s);
    XSync(dpy, 0 as ::core::ffi::c_int);
    (*s).xft_font = XftFontOpenName(dpy, screen_num, DEFAULT_XFT_FONT.as_ptr());
    if (*s).xft_font.is_null() {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"screen.c\0" as *const u8 as *const ::core::ffi::c_char,
            451 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(b"Failed to open font\n\0" as *const u8 as *const ::core::ffi::c_char);
        fflush(stdout);
    } else {
        if XftColorAllocName(
            dpy,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset(screen_num as isize))
            .root_visual,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset(screen_num as isize))
            .cmap,
            defaults.fgcolor_string,
            &raw mut (*s).xft_fg_color,
        ) == 0
        {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"screen.c\0" as *const u8 as *const ::core::ffi::c_char,
                459 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"Failed to allocate font fg color\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(stdout);
            XftFontClose(dpy, (*s).xft_font);
            (*s).xft_font = ::core::ptr::null_mut::<XftFont>();
        }
        if XftColorAllocName(
            dpy,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset(screen_num as isize))
            .root_visual,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset(screen_num as isize))
            .cmap,
            defaults.bgcolor_string,
            &raw mut (*s).xft_bg_color,
        ) == 0
        {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"screen.c\0" as *const u8 as *const ::core::ffi::c_char,
                467 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"Failed to allocate font fg color\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(stdout);
            XftFontClose(dpy, (*s).xft_font);
            (*s).xft_font = ::core::ptr::null_mut::<XftFont>();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn activate_screen(mut s: *mut rp_screen) {
    XChangeProperty(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*s).screen_num as isize))
        .root,
        _net_supported,
        XA_ATOM,
        32 as ::core::ffi::c_int,
        PropModeReplace,
        &raw mut _net_wm_pid as *mut ::core::ffi::c_uchar,
        1 as ::core::ffi::c_int,
    );
    XChangeProperty(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*s).screen_num as isize))
        .root,
        _net_wm_name,
        xa_utf8_string,
        8 as ::core::ffi::c_int,
        PropModeReplace,
        b"ratpoison\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        9 as ::core::ffi::c_int,
    );
    XMapWindow(dpy, (*s).key_window);
}
#[no_mangle]
pub unsafe extern "C" fn deactivate_screen(mut s: *mut rp_screen) {
    XUnmapWindow(dpy, (*s).key_window);
    XDeleteProperty(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*s).screen_num as isize))
        .root,
        _net_supported,
    );
    XDeleteProperty(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*s).screen_num as isize))
        .root,
        _net_wm_name,
    );
}
unsafe extern "C" fn is_rp_window_for_given_screen(
    mut w: Window,
    mut s: *mut rp_screen,
) -> ::core::ffi::c_int {
    if w != (*s).key_window
        && w != (*s).bar_window
        && w != (*s).input_window
        && w != (*s).frame_window
        && w != (*s).help_window
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn is_rp_window(mut w: Window) -> ::core::ffi::c_int {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if is_rp_window_for_given_screen(w, cur) != 0 {
            return 1 as ::core::ffi::c_int;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn screen_dump(mut screen: *mut rp_screen) -> *mut ::core::ffi::c_char {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    s = sbuf_new(0 as size_t);
    if rp_have_xrandr != 0 {
        sbuf_printf(
            s,
            b"%s \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sbuf_get((*screen).xrandr.name as *mut sbuf),
        );
    }
    sbuf_printf_concat(
        s,
        b"%d %d %d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        (*screen).number,
        (*screen).left,
        (*screen).top,
        (*screen).width,
        (*screen).height,
        if rp_current_screen == screen {
            1 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        },
    );
    tmp = sbuf_get(s);
    free(s as *mut ::core::ffi::c_void);
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn screen_count() -> ::core::ffi::c_int {
    return list_size(&raw mut rp_screens);
}
#[no_mangle]
pub unsafe extern "C" fn screen_next() -> *mut rp_screen {
    return ({
        let mut ret: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
        let mut a_head: *mut list_head = &raw mut rp_screens;
        if (*rp_current_screen).node.next == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*rp_current_screen).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
        ret
    });
}
#[no_mangle]
pub unsafe extern "C" fn screen_prev() -> *mut rp_screen {
    return ({
        let mut ret: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
        let mut a_head: *mut list_head = &raw mut rp_screens;
        if (*rp_current_screen).node.prev == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*rp_current_screen).node.prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
        ret
    });
}
unsafe extern "C" fn screen_remove_current() {
    let mut new_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut new_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur_win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut cur_frame: ::core::ffi::c_int = 0;
    cur_win = current_window();
    new_screen = screen_next();
    cur_frame = (*new_screen).current_frame;
    new_frame = screen_get_frame(new_screen, cur_frame);
    set_active_frame(new_frame, 1 as ::core::ffi::c_int);
    hide_window(cur_win);
}
#[no_mangle]
pub unsafe extern "C" fn screen_update(
    mut s: *mut rp_screen,
    mut left: ::core::ffi::c_int,
    mut top: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
) {
    let mut f: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut oldwidth: ::core::ffi::c_int = 0;
    let mut oldheight: ::core::ffi::c_int = 0;
    if (*s).width == width && (*s).height == height && (*s).left == left && (*s).top == top {
        return;
    }
    oldwidth = (*s).width;
    oldheight = (*s).height;
    (*s).left = left;
    (*s).top = top;
    (*s).width = width;
    (*s).height = height;
    XMoveResizeWindow(
        dpy,
        (*s).help_window,
        (*s).left,
        (*s).top,
        (*s).width as ::core::ffi::c_uint,
        (*s).height as ::core::ffi::c_uint,
    );
    f = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*f).node != &raw mut (*s).frames {
        (*f).x = (*f).x * width / oldwidth;
        (*f).width = (*f).width * width / oldwidth;
        (*f).y = (*f).y * height / oldheight;
        (*f).height = (*f).height * height / oldheight;
        maximize_all_windows_in_frame(f);
        f = ({
            let mut __mptr: *const list_head = (*f).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
}
#[no_mangle]
pub unsafe extern "C" fn screen_add(mut rr_output: ::core::ffi::c_int) -> *mut rp_screen {
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    screen = xmalloc(::core::mem::size_of::<rp_screen>() as size_t) as *mut rp_screen;
    list_add(&raw mut (*screen).node, &raw mut rp_screens);
    (*screen).number = numset_request(rp_glob_screen.numset);
    if rp_have_xrandr != 0 {
        xrandr_fill_screen(rr_output, screen);
    }
    init_screen(screen);
    init_frame_list(screen);
    if screen_count() == 1 as ::core::ffi::c_int {
        rp_current_screen = screen;
        change_windows_screen(::core::ptr::null_mut::<rp_screen>(), rp_current_screen);
        set_window_focus((*rp_current_screen).key_window);
    }
    return screen;
}
#[no_mangle]
pub unsafe extern "C" fn screen_del(mut s: *mut rp_screen) {
    if s == rp_current_screen {
        if screen_count() == 1 as ::core::ffi::c_int {
            hide_screen_windows(s);
            rp_current_screen = ::core::ptr::null_mut::<rp_screen>();
        } else {
            screen_remove_current();
        }
    } else {
        hide_screen_windows(s);
    }
    change_windows_screen(s, rp_current_screen);
    numset_release(rp_glob_screen.numset, (*s).number);
    screen_free(s);
    list_del(&raw mut (*s).node);
    free(s as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn screen_free(mut s: *mut rp_screen) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = (*s).frames.next;
    frame = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    tmp = (*iter).next;
    while iter != &raw mut (*s).frames {
        frame_free(s, frame);
        iter = tmp;
        frame = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        tmp = (*iter).next;
    }
    deactivate_screen(s);
    XDestroyWindow(dpy, (*s).bar_window);
    XDestroyWindow(dpy, (*s).key_window);
    XDestroyWindow(dpy, (*s).input_window);
    XDestroyWindow(dpy, (*s).frame_window);
    XDestroyWindow(dpy, (*s).help_window);
    if !(*s).xft_font.is_null() {
        XftColorFree(
            dpy,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*s).screen_num as isize))
            .root_visual,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*s).screen_num as isize))
            .cmap,
            &raw mut (*s).xft_fg_color,
        );
        XftColorFree(
            dpy,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*s).screen_num as isize))
            .root_visual,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*s).screen_num as isize))
            .cmap,
            &raw mut (*s).xft_bg_color,
        );
        XftFontClose(dpy, (*s).xft_font);
    }
    XFreeCursor(dpy, (*s).rat);
    XFreeColormap(dpy, (*s).def_cmap);
    XFreeGC(dpy, (*s).normal_gc);
    XFreeGC(dpy, (*s).inverse_gc);
    free((*s).display_string as *mut ::core::ffi::c_void);
    if rp_have_xrandr != 0 {
        free((*s).xrandr.name as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn screen_free_final() {
    XSelectInput(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*(dpy as _XPrivDisplay)).default_screen as isize))
        .root,
        0 as ::core::ffi::c_long,
    );
    numset_free(rp_glob_screen.numset);
}
