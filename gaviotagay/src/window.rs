extern "C" {
    pub type _XGC;
    pub type _XDisplay;
    pub type _XPrivate;
    pub type _XrmHashBucketRec;
    pub type _XOC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn XFree(_: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn XGetTransientForHint(_: *mut Display, _: Window, _: *mut Window) -> ::core::ffi::c_int;
    fn XGetWindowProperty(
        _: *mut Display,
        _: Window,
        _: Atom,
        _: ::core::ffi::c_long,
        _: ::core::ffi::c_long,
        _: ::core::ffi::c_int,
        _: Atom,
        _: *mut Atom,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_ulong,
        _: *mut ::core::ffi::c_ulong,
        _: *mut *mut ::core::ffi::c_uchar,
    ) -> ::core::ffi::c_int;
    fn XInstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XQueryPointer(
        _: *mut Display,
        _: Window,
        _: *mut Window,
        _: *mut Window,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XSelectInput(_: *mut Display, _: Window, _: ::core::ffi::c_long) -> ::core::ffi::c_int;
    fn XSetWindowBorder(_: *mut Display, _: Window, _: ::core::ffi::c_ulong) -> ::core::ffi::c_int;
    fn XSync(_: *mut Display, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XUninstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XWarpPointer(
        _: *mut Display,
        _: Window,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn list_del(entry: *mut list_head);
    fn list_add_tail(new: *mut list_head, head: *mut list_head);
    fn numset_new() -> *mut numset;
    fn numset_free(ns: *mut numset);
    fn XAllocSizeHints() -> *mut XSizeHints;
    static mut rp_current_group: *mut rp_group;
    static mut rp_children: list_head;
    static mut defaults: rp_defaults;
    static mut rp_screens: list_head;
    static mut rp_current_screen: *mut rp_screen;
    static mut rp_glob_screen: rp_global_screen;
    static mut dpy: *mut Display;
    static mut _net_wm_pid: Atom;
    static mut ignore_badwindow: ::core::ffi::c_int;
    static mut rp_switch_win_hook: list_head;
    fn set_rp_window_focus(win: *mut rp_window);
    fn window_is_transient(win: *mut rp_window) -> ::core::ffi::c_int;
    fn maximize(win: *mut rp_window);
    fn unhide_window(win: *mut rp_window);
    fn hide_others(win: *mut rp_window);
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_copy(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_clear(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn update_window_names(s: *mut rp_screen, fmt: *mut ::core::ffi::c_char);
    fn set_frames_window(frame: *mut rp_frame, win: *mut rp_window) -> *mut rp_window;
    fn find_windows_frame(win: *mut rp_window) -> *mut rp_frame;
    fn current_window() -> *mut rp_window;
    fn set_active_frame(frame: *mut rp_frame, force_indicator: ::core::ffi::c_int);
    fn current_frame() -> *mut rp_frame;
    fn screen_get_frame(s: *mut rp_screen, frame_num: ::core::ffi::c_int) -> *mut rp_frame;
    fn screen_find_frame_by_frame(s: *mut rp_screen, f: *mut rp_frame) -> *mut rp_frame;
    fn group_add_window(g: *mut rp_group, w: *mut rp_window);
    fn groups_del_window(win: *mut rp_window);
    fn groups_unmap_window(win: *mut rp_window);
    fn groups_find_group_by_group(g: *mut rp_group) -> *mut rp_group;
    fn group_last_window(g: *mut rp_group, screen: *mut rp_screen) -> *mut rp_window;
    fn hook_run(hook: *mut list_head);
    fn format_string(
        fmt: *mut ::core::ffi::c_char,
        win_elem: *mut rp_window_elem,
        buffer: *mut sbuf,
    );
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn str_comp(
        s1: *mut ::core::ffi::c_char,
        s2: *mut ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type XID = ::core::ffi::c_ulong;
pub type Atom = ::core::ffi::c_ulong;
pub type VisualID = ::core::ffi::c_ulong;
pub type Window = XID;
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
pub const None_0: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const StructureNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 17 as ::core::ffi::c_int;
pub const FocusChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 21 as ::core::ffi::c_int;
pub const PropertyChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 22 as ::core::ffi::c_int;
pub const ColormapChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 23 as ::core::ffi::c_int;
pub const Success: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XA_CARDINAL: Atom = 6 as ::core::ffi::c_int as Atom;
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PMaxSize: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 5 as ::core::ffi::c_int;
pub const PAspect: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 7 as ::core::ffi::c_int;
pub const WithdrawnState: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MESSAGE_NO_MANAGED_WINDOWS: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"No managed windows\0")
};
pub const WIN_EVENTS: ::core::ffi::c_long =
    StructureNotifyMask | PropertyChangeMask | ColormapChangeMask | FocusChangeMask;
pub const EMPTY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const WIN_NAME_RES_CLASS: ::core::ffi::c_int = 1;
pub const WIN_NAME_RES_NAME: ::core::ffi::c_int = 2;
#[no_mangle]
pub static mut rp_unmapped_window: list_head = unsafe {
    list_head {
        next: &raw const rp_unmapped_window as *mut list_head,
        prev: &raw const rp_unmapped_window as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_mapped_window: list_head = unsafe {
    list_head {
        next: &raw const rp_mapped_window as *mut list_head,
        prev: &raw const rp_mapped_window as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_window_numset: *mut numset = ::core::ptr::null::<numset>() as *mut numset;
unsafe extern "C" fn get_mouse_position(
    mut win: *mut rp_window,
    mut mouse_x: *mut ::core::ffi::c_int,
    mut mouse_y: *mut ::core::ffi::c_int,
) {
    let mut root_win: Window = 0;
    let mut child_win: Window = 0;
    let mut root_x: ::core::ffi::c_int = 0;
    let mut root_y: ::core::ffi::c_int = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    XQueryPointer(
        dpy,
        (*(*win).scr).root,
        &raw mut root_win,
        &raw mut child_win,
        mouse_x,
        mouse_y,
        &raw mut root_x,
        &raw mut root_y,
        &raw mut mask,
    );
}
#[no_mangle]
pub unsafe extern "C" fn free_window(mut w: *mut rp_window) {
    if w.is_null() {
        return;
    }
    free((*w).user_name as *mut ::core::ffi::c_void);
    free((*w).res_name as *mut ::core::ffi::c_void);
    free((*w).res_class as *mut ::core::ffi::c_void);
    free((*w).wm_name as *mut ::core::ffi::c_void);
    XFree((*w).hints as *mut ::core::ffi::c_void);
    free(w as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn update_window_gravity(mut win: *mut rp_window) {
    if (*win).transient != 0 {
        (*win).gravity = defaults.trans_gravity;
    } else if (*(*win).hints).flags & PMaxSize != 0 || (*(*win).hints).flags & PAspect != 0 {
        (*win).gravity = defaults.maxsize_gravity;
    } else {
        (*win).gravity = defaults.win_gravity;
    };
}
#[no_mangle]
pub unsafe extern "C" fn window_name(mut win: *mut rp_window) -> *mut ::core::ffi::c_char {
    if win.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if (*win).named != 0 {
        return (*win).user_name;
    }
    match defaults.win_name {
        WIN_NAME_RES_NAME => {
            if !(*win).res_name.is_null() {
                return (*win).res_name;
            } else {
                return (*win).user_name;
            }
        }
        WIN_NAME_RES_CLASS => {
            if !(*win).res_class.is_null() {
                return (*win).res_class;
            } else {
                return (*win).user_name;
            }
        }
        _ => {
            if !(*win).wm_name.is_null() {
                return (*win).wm_name;
            } else {
                return (*win).user_name;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn get_child_info(mut w: Window) -> *mut rp_child_info {
    let mut cur: *mut rp_child_info = ::core::ptr::null_mut::<rp_child_info>();
    let mut status: ::core::ffi::c_int = 0;
    let mut pid: ::core::ffi::c_int = 0;
    let mut type_ret: Atom = 0;
    let mut format_ret: ::core::ffi::c_int = 0;
    let mut nitems: ::core::ffi::c_ulong = 0;
    let mut bytes_after: ::core::ffi::c_ulong = 0;
    let mut req: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    status = XGetWindowProperty(
        dpy,
        w,
        _net_wm_pid,
        0 as ::core::ffi::c_long,
        0 as ::core::ffi::c_long,
        False,
        XA_CARDINAL,
        &raw mut type_ret,
        &raw mut format_ret,
        &raw mut nitems,
        &raw mut bytes_after,
        &raw mut req,
    );
    if status != Success || req.is_null() {
        return ::core::ptr::null_mut::<rp_child_info>();
    }
    XFree(req as *mut ::core::ffi::c_void);
    status = XGetWindowProperty(
        dpy,
        w,
        _net_wm_pid,
        0 as ::core::ffi::c_long,
        bytes_after
            .wrapping_div(4 as ::core::ffi::c_ulong)
            .wrapping_add(
                (if bytes_after.wrapping_rem(4 as ::core::ffi::c_ulong) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as ::core::ffi::c_ulong,
            ) as ::core::ffi::c_long,
        False,
        XA_CARDINAL,
        &raw mut type_ret,
        &raw mut format_ret,
        &raw mut nitems,
        &raw mut bytes_after,
        &raw mut req,
    );
    if status != Success || req.is_null() {
        return ::core::ptr::null_mut::<rp_child_info>();
    }
    pid = *(req as *mut ::core::ffi::c_int);
    XFree(req as *mut ::core::ffi::c_void);
    cur = ({
        let mut __mptr: *const list_head = rp_children.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_child_info
    }) as *mut rp_child_info;
    while &raw mut (*cur).node != &raw mut rp_children {
        if pid == (*cur).pid {
            return cur as *mut rp_child_info;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_child_info
        }) as *mut rp_child_info;
    }
    return ::core::ptr::null_mut::<rp_child_info>();
}
#[no_mangle]
pub unsafe extern "C" fn add_to_window_list(
    mut s: *mut rp_screen,
    mut w: Window,
) -> *mut rp_window {
    let mut child_info: *mut rp_child_info = ::core::ptr::null_mut::<rp_child_info>();
    let mut new_window: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut group: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut frame_num: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    new_window = xmalloc(::core::mem::size_of::<rp_window>() as size_t) as *mut rp_window;
    (*new_window).w = w;
    (*new_window).scr = s;
    (*new_window).last_access = 0 as ::core::ffi::c_int;
    (*new_window).state = WithdrawnState;
    (*new_window).number = -(1 as ::core::ffi::c_int);
    (*new_window).frame_number = EMPTY;
    (*new_window).intended_frame_number = -(1 as ::core::ffi::c_int);
    (*new_window).named = 0 as ::core::ffi::c_int;
    (*new_window).hints = XAllocSizeHints();
    (*new_window).colormap = (*(*(dpy as _XPrivDisplay))
        .screens
        .offset((*s).screen_num as isize))
    .cmap;
    (*new_window).transient =
        XGetTransientForHint(dpy, (*new_window).w, &raw mut (*new_window).transient_for);
    update_window_gravity(new_window);
    get_mouse_position(
        new_window,
        &raw mut (*new_window).mouse_x,
        &raw mut (*new_window).mouse_y,
    );
    XSelectInput(dpy, (*new_window).w, WIN_EVENTS);
    (*new_window).user_name = xstrdup(b"Unnamed\0" as *const u8 as *const ::core::ffi::c_char);
    (*new_window).wm_name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*new_window).res_name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*new_window).res_class = ::core::ptr::null_mut::<::core::ffi::c_char>();
    list_add_tail(&raw mut (*new_window).node, &raw mut rp_unmapped_window);
    child_info = get_child_info(w);
    if !child_info.is_null() && (*child_info).window_mapped == 0 {
        let mut frame: *mut rp_frame =
            screen_find_frame_by_frame((*child_info).screen, (*child_info).frame);
        group = groups_find_group_by_group((*child_info).group);
        if !frame.is_null() {
            frame_num = (*frame).number;
        }
        (*child_info).window_mapped = 1 as ::core::ffi::c_int;
    }
    if !group.is_null() {
        group_add_window(group, new_window);
    } else {
        group_add_window(rp_current_group, new_window);
    }
    if frame_num >= 0 as ::core::ffi::c_int {
        (*new_window).intended_frame_number = frame_num;
    }
    return new_window;
}
#[no_mangle]
pub unsafe extern "C" fn find_window_in_list(
    mut w: Window,
    mut list: *mut list_head,
) -> *mut rp_window {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = ({
        let mut __mptr: *const list_head = (*list).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*cur).node != list {
        if (*cur).w == w {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    return ::core::ptr::null_mut::<rp_window>();
}
#[no_mangle]
pub unsafe extern "C" fn find_window(mut w: Window) -> *mut rp_window {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = find_window_in_list(w, &raw mut rp_mapped_window);
    if win.is_null() {
        win = find_window_in_list(w, &raw mut rp_unmapped_window);
        !win.is_null();
    }
    return win;
}
#[no_mangle]
pub unsafe extern "C" fn set_current_window(mut win: *mut rp_window) {
    set_frames_window(current_frame(), win);
}
#[no_mangle]
pub unsafe extern "C" fn find_window_number(mut n: ::core::ffi::c_int) -> *mut rp_window {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*cur).node != &raw mut rp_mapped_window {
        if n == (*cur).number {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    return ::core::ptr::null_mut::<rp_window>();
}
#[no_mangle]
pub unsafe extern "C" fn find_window_name(
    mut name: *mut ::core::ffi::c_char,
    mut exact_match: ::core::ffi::c_int,
) -> *mut rp_window {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    if exact_match == 0 {
        cur = ({
            let mut __mptr: *const list_head = (*rp_current_group).mapped_windows.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
        while &raw mut (*cur).node != &raw mut (*rp_current_group).mapped_windows {
            if str_comp(name, window_name((*cur).win), strlen(name)) != 0 {
                return (*cur).win;
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window_elem
            }) as *mut rp_window_elem;
        }
    } else {
        cur = ({
            let mut __mptr: *const list_head = (*rp_current_group).mapped_windows.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
        while &raw mut (*cur).node != &raw mut (*rp_current_group).mapped_windows {
            if strcmp(name, window_name((*cur).win)) == 0 {
                return (*cur).win;
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window_elem
            }) as *mut rp_window_elem;
        }
    }
    return ::core::ptr::null_mut::<rp_window>();
}
#[no_mangle]
pub unsafe extern "C" fn find_window_prev(mut w: *mut rp_window) -> *mut rp_window {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if w.is_null() {
        return ::core::ptr::null_mut::<rp_window>();
    }
    cur = ({
        let mut ret: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
        let mut a_head: *mut list_head = &raw mut rp_mapped_window;
        if (*w).node.prev == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window
            }) as *mut rp_window;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*w).node.prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window
            }) as *mut rp_window;
        }
        ret
    }) as *mut rp_window;
    while cur != w {
        if find_windows_frame(cur).is_null() {
            return cur;
        }
        cur = ({
            let mut ret: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
            let mut a_head: *mut list_head = &raw mut rp_mapped_window;
            if (*cur).node.prev == a_head {
                ret = ({
                    let mut __mptr: *const list_head = (*a_head).prev;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(144 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window
                }) as *mut rp_window;
            } else {
                ret = ({
                    let mut __mptr: *const list_head = (*cur).node.prev;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(144 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window
                }) as *mut rp_window;
            }
            ret
        }) as *mut rp_window;
    }
    return ::core::ptr::null_mut::<rp_window>();
}
#[no_mangle]
pub unsafe extern "C" fn find_window_next(mut w: *mut rp_window) -> *mut rp_window {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if w.is_null() {
        return ::core::ptr::null_mut::<rp_window>();
    }
    cur = ({
        let mut ret: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
        let mut a_head: *mut list_head = &raw mut rp_mapped_window;
        if (*w).node.next == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window
            }) as *mut rp_window;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*w).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window
            }) as *mut rp_window;
        }
        ret
    }) as *mut rp_window;
    while cur != w {
        if find_windows_frame(cur).is_null() {
            return cur;
        }
        cur = ({
            let mut ret: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
            let mut a_head: *mut list_head = &raw mut rp_mapped_window;
            if (*cur).node.next == a_head {
                ret = ({
                    let mut __mptr: *const list_head = (*a_head).next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(144 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window
                }) as *mut rp_window;
            } else {
                ret = ({
                    let mut __mptr: *const list_head = (*cur).node.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(144 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window
                }) as *mut rp_window;
            }
            ret
        }) as *mut rp_window;
    }
    return ::core::ptr::null_mut::<rp_window>();
}
#[no_mangle]
pub unsafe extern "C" fn find_window_other(mut screen: *mut rp_screen) -> *mut rp_window {
    return group_last_window(rp_current_group, screen);
}
#[no_mangle]
pub unsafe extern "C" fn insert_into_list(mut win: *mut rp_window, mut list: *mut list_head) {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = ({
        let mut __mptr: *const list_head = (*list).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*cur).node != list {
        if (*cur).number > (*win).number {
            list_add_tail(&raw mut (*win).node, &raw mut (*cur).node);
            return;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    list_add_tail(&raw mut (*win).node, list);
}
unsafe extern "C" fn save_mouse_position(mut win: *mut rp_window) {
    let mut root_win: Window = 0;
    let mut child_win: Window = 0;
    let mut root_x: ::core::ffi::c_int = 0;
    let mut root_y: ::core::ffi::c_int = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    ignore_badwindow += 1;
    XQueryPointer(
        dpy,
        (*win).w,
        &raw mut root_win,
        &raw mut child_win,
        &raw mut root_x,
        &raw mut root_y,
        &raw mut (*win).mouse_x,
        &raw mut (*win).mouse_y,
        &raw mut mask,
    );
    ignore_badwindow -= 1;
}
#[no_mangle]
pub unsafe extern "C" fn give_window_focus(mut win: *mut rp_window, mut last_win: *mut rp_window) {
    static mut counter: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if !last_win.is_null() && win != last_win {
        save_mouse_position(last_win);
        XSetWindowBorder(dpy, (*last_win).w, rp_glob_screen.bw_color);
    }
    if win.is_null() {
        return;
    }
    counter += 1;
    (*win).last_access = counter;
    unhide_window(win);
    if defaults.warp != 0 {
        XWarpPointer(
            dpy,
            None_0 as Window,
            (*win).w,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_uint,
            0 as ::core::ffi::c_uint,
            (*win).mouse_x,
            (*win).mouse_y,
        );
    }
    if !last_win.is_null() {
        XUninstallColormap(dpy, (*last_win).colormap);
    }
    XInstallColormap(dpy, (*win).colormap);
    XSetWindowBorder(dpy, (*win).w, rp_glob_screen.fw_color);
    rp_current_screen = (*win).scr;
    set_rp_window_focus(win);
    XSync(dpy, False);
}
#[no_mangle]
pub unsafe extern "C" fn set_active_window(mut win: *mut rp_window) {
    set_active_window_body(win, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn set_active_window_force(mut win: *mut rp_window) {
    set_active_window_body(win, 1 as ::core::ffi::c_int);
}
unsafe extern "C" fn find_frame_non_dedicated(
    mut current_screen: *mut rp_screen,
    mut current_frame_0: *mut rp_frame,
) -> *mut rp_frame {
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*screen).node != &raw mut rp_screens {
        if !(current_screen == screen) {
            cur = ({
                let mut __mptr: *const list_head = (*screen).frames.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
            while &raw mut (*cur).node != &raw mut (*screen).frames {
                if (*cur).dedicated == 0 {
                    return cur;
                }
                cur = ({
                    let mut __mptr: *const list_head = (*cur).node.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(32 as ::core::ffi::c_ulong as isize))
                        as *mut rp_frame
                }) as *mut rp_frame;
            }
        }
        screen = ({
            let mut __mptr: *const list_head = (*screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
#[no_mangle]
pub unsafe extern "C" fn set_active_window_body(
    mut win: *mut rp_window,
    mut force: ::core::ffi::c_int,
) {
    let mut last_win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut last_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    if win.is_null() {
        return;
    }
    if (*win).intended_frame_number >= 0 as ::core::ffi::c_int {
        frame = screen_get_frame(rp_current_screen, (*win).intended_frame_number);
        (*win).intended_frame_number = -(1 as ::core::ffi::c_int);
        if frame != current_frame() {
            last_frame = current_frame();
        }
    }
    if frame.is_null() {
        frame = screen_get_frame(rp_current_screen, (*rp_current_screen).current_frame);
    }
    if (*frame).dedicated != 0 && force == 0 {
        let mut non_dedicated: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
        non_dedicated = find_frame_non_dedicated(rp_current_screen, frame);
        if !non_dedicated.is_null() {
            last_frame = frame;
            frame = non_dedicated;
            set_active_frame(frame, 0 as ::core::ffi::c_int);
        }
    }
    last_win = set_frames_window(frame, win);
    !last_win.is_null();
    maximize(win);
    give_window_focus(win, last_win);
    if window_is_transient(win) == 0 {
        hide_others(win);
    }
    update_window_names((*win).scr, defaults.window_fmt);
    XSync(dpy, False);
    if !last_frame.is_null() {
        set_active_frame(last_frame, 0 as ::core::ffi::c_int);
    }
    hook_run(&raw mut rp_switch_win_hook);
}
#[no_mangle]
pub unsafe extern "C" fn goto_window(mut win: *mut rp_window) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    if current_window() == win {
        return;
    }
    frame = find_windows_frame(win);
    if !frame.is_null() {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    } else {
        set_active_window(win);
    };
}
#[no_mangle]
pub unsafe extern "C" fn get_window_list(
    mut fmt: *mut ::core::ffi::c_char,
    mut delim: *mut ::core::ffi::c_char,
    mut buffer: *mut sbuf,
    mut mark_start: *mut ::core::ffi::c_int,
    mut mark_end: *mut ::core::ffi::c_int,
) {
    let mut we: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    if buffer.is_null() {
        return;
    }
    sbuf_clear(buffer);
    find_window_other(rp_current_screen);
    we = ({
        let mut __mptr: *const list_head = (*rp_current_group).mapped_windows.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*we).node != &raw mut (*rp_current_group).mapped_windows {
        if (*we).win == current_window() {
            *mark_start = strlen(sbuf_get(buffer)) as ::core::ffi::c_int;
        }
        if delim.is_null() {
            sbuf_concat(buffer, b" \0" as *const u8 as *const ::core::ffi::c_char);
        }
        format_string(fmt, we, buffer);
        if delim.is_null() {
            sbuf_concat(buffer, b" \0" as *const u8 as *const ::core::ffi::c_char);
        }
        if !delim.is_null() && (*we).node.next != &raw mut (*rp_current_group).mapped_windows {
            sbuf_concat(buffer, delim);
        }
        if (*we).win == current_window() {
            *mark_end = strlen(sbuf_get(buffer)) as ::core::ffi::c_int;
        }
        we = ({
            let mut __mptr: *const list_head = (*we).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
    }
    if strcmp(
        sbuf_get(buffer),
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        sbuf_copy(buffer, MESSAGE_NO_MANAGED_WINDOWS.as_ptr());
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_window_stuff() {
    rp_window_numset = numset_new();
}
#[no_mangle]
pub unsafe extern "C" fn free_window_stuff() {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = rp_unmapped_window.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    tmp = (*iter).next;
    while iter != &raw mut rp_unmapped_window {
        list_del(&raw mut (*cur).node);
        groups_del_window(cur);
        free_window(cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
        tmp = (*iter).next;
    }
    iter = rp_mapped_window.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    tmp = (*iter).next;
    while iter != &raw mut rp_mapped_window {
        list_del(&raw mut (*cur).node);
        groups_unmap_window(cur);
        groups_del_window(cur);
        free_window(cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
        tmp = (*iter).next;
    }
    numset_free(rp_window_numset);
}
#[no_mangle]
pub unsafe extern "C" fn win_get_frame(mut win: *mut rp_window) -> *mut rp_frame {
    if (*win).frame_number != EMPTY {
        return screen_get_frame((*win).scr, (*win).frame_number);
    } else {
        return ::core::ptr::null_mut::<rp_frame>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn change_windows_screen(
    mut old_screen: *mut rp_screen,
    mut new_screen: *mut rp_screen,
) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*win).node != &raw mut rp_mapped_window {
        if (*win).scr == old_screen {
            (*win).scr = new_screen;
        }
        win = ({
            let mut __mptr: *const list_head = (*win).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
}
