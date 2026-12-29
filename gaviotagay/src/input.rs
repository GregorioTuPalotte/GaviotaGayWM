extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _XGC;
    pub type _XDisplay;
    pub type _XOC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn exit(__status: ::core::ffi::c_int) -> !;
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn usleep(__useconds: __useconds_t) -> ::core::ffi::c_int;
    fn XGetModifierMapping(_: *mut Display) -> *mut XModifierKeymap;
    fn XKeysymToString(_: KeySym) -> *mut ::core::ffi::c_char;
    fn XCreateGC(_: *mut Display, _: Drawable, _: ::core::ffi::c_ulong, _: *mut XGCValues) -> GC;
    fn XKeycodeToKeysym(_: *mut Display, _: KeyCode, _: ::core::ffi::c_int) -> KeySym;
    fn XGetKeyboardMapping(
        _: *mut Display,
        _: KeyCode,
        _: ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
    ) -> *mut KeySym;
    fn XClearWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XDisplayKeycodes(
        _: *mut Display,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XFillRectangle(
        _: *mut Display,
        _: Drawable,
        _: GC,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XFlush(_: *mut Display) -> ::core::ffi::c_int;
    fn XFree(_: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn XFreeGC(_: *mut Display, _: GC) -> ::core::ffi::c_int;
    fn XFreeModifiermap(_: *mut XModifierKeymap) -> ::core::ffi::c_int;
    fn XGetInputFocus(
        _: *mut Display,
        _: *mut Window,
        _: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XGetWindowAttributes(
        _: *mut Display,
        _: Window,
        _: *mut XWindowAttributes,
    ) -> ::core::ffi::c_int;
    fn XGrabKey(
        _: *mut Display,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XInstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XKeysymToKeycode(_: *mut Display, _: KeySym) -> KeyCode;
    fn XMapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XMaskEvent(_: *mut Display, _: ::core::ffi::c_long, _: *mut XEvent) -> ::core::ffi::c_int;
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
    fn XLookupString(
        _: *mut XKeyEvent,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_int,
        _: *mut KeySym,
        _: *mut XComposeStatus,
    ) -> ::core::ffi::c_int;
    static mut defaults: rp_defaults;
    static mut rp_font_width: ::core::ffi::c_int;
    static mut rp_current_screen: *mut rp_screen;
    static mut rp_glob_screen: rp_global_screen;
    static mut dpy: *mut Display;
    static mut rp_modifier_info: modifier_info;
    fn set_window_focus(window: Window);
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
    fn sbuf_free_struct(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn hide_bar(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn bar_y(s: *mut rp_screen, height: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn bar_x(s: *mut rp_screen, width: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn current_window() -> *mut rp_window;
    fn input_line_new(
        prompt: *mut ::core::ffi::c_char,
        preinput: *mut ::core::ffi::c_char,
        history_id: ::core::ffi::c_int,
        style: completion_styles,
        fn_0: completion_fn,
    ) -> *mut rp_input_line;
    fn input_line_free(line: *mut rp_input_line);
    fn execute_edit_action(
        line: *mut rp_input_line,
        ch: KeySym,
        modifier: ::core::ffi::c_uint,
        keysym_buf: *mut ::core::ffi::c_char,
    ) -> edit_status;
    fn history_reset();
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn XkbQueryExtension(
        _: *mut Display,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XkbLibraryVersion(
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XkbKeycodeToKeysym(
        _: *mut Display,
        _: KeyCode,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
    ) -> KeySym;
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __useconds_t = ::core::ffi::c_uint;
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
pub type Time = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Drawable = XID;
pub type Font = XID;
pub type Pixmap = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type KeySym = XID;
pub type KeyCode = ::core::ffi::c_uchar;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XModifierKeymap {
    pub max_keypermod: ::core::ffi::c_int,
    pub modifiermap: *mut KeyCode,
}
pub type Display = _XDisplay;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XKeyEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: Time,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub x_root: ::core::ffi::c_int,
    pub y_root: ::core::ffi::c_int,
    pub state: ::core::ffi::c_uint,
    pub keycode: ::core::ffi::c_uint,
    pub same_screen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XButtonEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: Time,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub x_root: ::core::ffi::c_int,
    pub y_root: ::core::ffi::c_int,
    pub state: ::core::ffi::c_uint,
    pub button: ::core::ffi::c_uint,
    pub same_screen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XMotionEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: Time,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub x_root: ::core::ffi::c_int,
    pub y_root: ::core::ffi::c_int,
    pub state: ::core::ffi::c_uint,
    pub is_hint: ::core::ffi::c_char,
    pub same_screen: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XCrossingEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: Time,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub x_root: ::core::ffi::c_int,
    pub y_root: ::core::ffi::c_int,
    pub mode: ::core::ffi::c_int,
    pub detail: ::core::ffi::c_int,
    pub same_screen: ::core::ffi::c_int,
    pub focus: ::core::ffi::c_int,
    pub state: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XFocusChangeEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub mode: ::core::ffi::c_int,
    pub detail: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XKeymapEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub key_vector: [::core::ffi::c_char; 32],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XExposeEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub count: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XGraphicsExposeEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub drawable: Drawable,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub count: ::core::ffi::c_int,
    pub major_code: ::core::ffi::c_int,
    pub minor_code: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XNoExposeEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub drawable: Drawable,
    pub major_code: ::core::ffi::c_int,
    pub minor_code: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XVisibilityEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub state: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XCreateWindowEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub parent: Window,
    pub window: Window,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub border_width: ::core::ffi::c_int,
    pub override_redirect: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XDestroyWindowEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XUnmapEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
    pub from_configure: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XMapEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
    pub override_redirect: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XMapRequestEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub parent: Window,
    pub window: Window,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XReparentEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
    pub parent: Window,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub override_redirect: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XConfigureEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub border_width: ::core::ffi::c_int,
    pub above: Window,
    pub override_redirect: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XGravityEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XResizeRequestEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XConfigureRequestEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub parent: Window,
    pub window: Window,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub border_width: ::core::ffi::c_int,
    pub above: Window,
    pub detail: ::core::ffi::c_int,
    pub value_mask: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XCirculateEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
    pub place: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XCirculateRequestEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub parent: Window,
    pub window: Window,
    pub place: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XPropertyEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub atom: Atom,
    pub time: Time,
    pub state: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XSelectionClearEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub selection: Atom,
    pub time: Time,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XSelectionRequestEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub owner: Window,
    pub requestor: Window,
    pub selection: Atom,
    pub target: Atom,
    pub property: Atom,
    pub time: Time,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XSelectionEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub requestor: Window,
    pub selection: Atom,
    pub target: Atom,
    pub property: Atom,
    pub time: Time,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XColormapEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub colormap: Colormap,
    pub new: ::core::ffi::c_int,
    pub state: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XClientMessageEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub message_type: Atom,
    pub format: ::core::ffi::c_int,
    pub data: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub b: [::core::ffi::c_char; 20],
    pub s: [::core::ffi::c_short; 10],
    pub l: [::core::ffi::c_long; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XMappingEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub request: ::core::ffi::c_int,
    pub first_keycode: ::core::ffi::c_int,
    pub count: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XErrorEvent {
    pub type_0: ::core::ffi::c_int,
    pub display: *mut Display,
    pub resourceid: XID,
    pub serial: ::core::ffi::c_ulong,
    pub error_code: ::core::ffi::c_uchar,
    pub request_code: ::core::ffi::c_uchar,
    pub minor_code: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XAnyEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XGenericEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub extension: ::core::ffi::c_int,
    pub evtype: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XGenericEventCookie {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub extension: ::core::ffi::c_int,
    pub evtype: ::core::ffi::c_int,
    pub cookie: ::core::ffi::c_uint,
    pub data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union _XEvent {
    pub type_0: ::core::ffi::c_int,
    pub xany: XAnyEvent,
    pub xkey: XKeyEvent,
    pub xbutton: XButtonEvent,
    pub xmotion: XMotionEvent,
    pub xcrossing: XCrossingEvent,
    pub xfocus: XFocusChangeEvent,
    pub xexpose: XExposeEvent,
    pub xgraphicsexpose: XGraphicsExposeEvent,
    pub xnoexpose: XNoExposeEvent,
    pub xvisibility: XVisibilityEvent,
    pub xcreatewindow: XCreateWindowEvent,
    pub xdestroywindow: XDestroyWindowEvent,
    pub xunmap: XUnmapEvent,
    pub xmap: XMapEvent,
    pub xmaprequest: XMapRequestEvent,
    pub xreparent: XReparentEvent,
    pub xconfigure: XConfigureEvent,
    pub xgravity: XGravityEvent,
    pub xresizerequest: XResizeRequestEvent,
    pub xconfigurerequest: XConfigureRequestEvent,
    pub xcirculate: XCirculateEvent,
    pub xcirculaterequest: XCirculateRequestEvent,
    pub xproperty: XPropertyEvent,
    pub xselectionclear: XSelectionClearEvent,
    pub xselectionrequest: XSelectionRequestEvent,
    pub xselection: XSelectionEvent,
    pub xcolormap: XColormapEvent,
    pub xclient: XClientMessageEvent,
    pub xmapping: XMappingEvent,
    pub xerror: XErrorEvent,
    pub xkeymap: XKeymapEvent,
    pub xgeneric: XGenericEvent,
    pub xcookie: XGenericEventCookie,
    pub pad: [::core::ffi::c_long; 24],
}
pub type XEvent = _XEvent;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XComposeStatus {
    pub compose_ptr: XPointer,
    pub chars_matched: ::core::ffi::c_int,
}
pub type XComposeStatus = _XComposeStatus;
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
pub struct rp_completions {
    pub partial: *mut ::core::ffi::c_char,
    pub last_match: *mut sbuf,
    pub completion_list: list_head,
    pub complete_fn: completion_fn,
    pub virgin: ::core::ffi::c_ushort,
    pub style: completion_styles,
}
pub type completion_styles = ::core::ffi::c_uint;
pub const SUBSTRING: completion_styles = 1;
pub const BASIC: completion_styles = 0;
pub type completion_fn = Option<unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_input_line {
    pub buffer: *mut ::core::ffi::c_char,
    pub prompt: *mut ::core::ffi::c_char,
    pub saved: *mut ::core::ffi::c_char,
    pub position: size_t,
    pub length: size_t,
    pub size: size_t,
    pub compl: *mut rp_completions,
    pub selection: Atom,
    pub history_id: ::core::ffi::c_int,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct modifier_info {
    pub meta_mod_mask: ::core::ffi::c_uint,
    pub alt_mod_mask: ::core::ffi::c_uint,
    pub super_mod_mask: ::core::ffi::c_uint,
    pub hyper_mod_mask: ::core::ffi::c_uint,
    pub num_lock_mask: ::core::ffi::c_uint,
    pub scroll_lock_mask: ::core::ffi::c_uint,
}
pub type edit_status = ::core::ffi::c_uint;
pub const EDIT_NO_OP: edit_status = 6;
pub const EDIT_DONE: edit_status = 5;
pub const EDIT_ABORT: edit_status = 4;
pub const EDIT_COMPLETE: edit_status = 3;
pub const EDIT_MOVE: edit_status = 2;
pub const EDIT_DELETE: edit_status = 1;
pub const EDIT_INSERT: edit_status = 0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EXIT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XK_Scroll_Lock: ::core::ffi::c_int = 65300;
pub const XK_Mode_switch: ::core::ffi::c_int = 0xff7e as ::core::ffi::c_int;
pub const XK_Num_Lock: ::core::ffi::c_int = 0xff7f as ::core::ffi::c_int;
pub const XK_Shift_L: ::core::ffi::c_int = 0xffe1 as ::core::ffi::c_int;
pub const XK_Meta_L: ::core::ffi::c_int = 65511;
pub const XK_Meta_R: ::core::ffi::c_int = 65512;
pub const XK_Alt_L: ::core::ffi::c_int = 65513;
pub const XK_Alt_R: ::core::ffi::c_int = 65514;
pub const XK_Super_L: ::core::ffi::c_int = 65515;
pub const XK_Super_R: ::core::ffi::c_int = 65516;
pub const XK_Hyper_L: ::core::ffi::c_int = 65517;
pub const XK_Hyper_R: ::core::ffi::c_int = 0xffee as ::core::ffi::c_int;
pub const XK_ISO_Lock: ::core::ffi::c_int = 0xfe01 as ::core::ffi::c_int;
pub const XK_ISO_Level5_Lock: ::core::ffi::c_int = 0xfe13 as ::core::ffi::c_int;
pub const KeyPressMask: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 0 as ::core::ffi::c_int;
pub const KeyRelease: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const ShiftMask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const LockMask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const ControlMask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const Mod1Mask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const Mod2Mask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const Mod3Mask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 5 as ::core::ffi::c_int;
pub const Mod4Mask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const Mod5Mask: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int;
pub const GrabModeAsync: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GXxor: ::core::ffi::c_int = 0x6 as ::core::ffi::c_int;
pub const GCFunction: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 0 as ::core::ffi::c_int;
pub const GCForeground: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 2 as ::core::ffi::c_int;
pub const True: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XkbMajorVersion: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const RP_SHIFT_MASK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const RP_CONTROL_MASK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const RP_META_MASK: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const RP_ALT_MASK: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const RP_SUPER_MASK: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const RP_HYPER_MASK: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const STYLE_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn x11_mask_to_rp_mask(mut mask: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut result: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    result |= (if mask & ShiftMask as ::core::ffi::c_uint != 0 {
        RP_SHIFT_MASK
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    result |= (if mask & ControlMask as ::core::ffi::c_uint != 0 {
        RP_CONTROL_MASK
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    result |= (if mask & rp_modifier_info.meta_mod_mask != 0 {
        RP_META_MASK
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    result |= (if mask & rp_modifier_info.alt_mod_mask != 0 {
        RP_ALT_MASK
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    result |= (if mask & rp_modifier_info.hyper_mod_mask != 0 {
        RP_HYPER_MASK
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    result |= (if mask & rp_modifier_info.super_mod_mask != 0 {
        RP_SUPER_MASK
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn rp_mask_to_x11_mask(mut mask: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut result: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    result |= (if mask & RP_SHIFT_MASK as ::core::ffi::c_uint != 0 {
        ShiftMask
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    result |= (if mask & RP_CONTROL_MASK as ::core::ffi::c_uint != 0 {
        ControlMask
    } else {
        0 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    result |= if mask & RP_META_MASK as ::core::ffi::c_uint != 0 {
        rp_modifier_info.meta_mod_mask
    } else {
        0 as ::core::ffi::c_uint
    };
    result |= if mask & RP_ALT_MASK as ::core::ffi::c_uint != 0 {
        rp_modifier_info.alt_mod_mask
    } else {
        0 as ::core::ffi::c_uint
    };
    result |= if mask & RP_HYPER_MASK as ::core::ffi::c_uint != 0 {
        rp_modifier_info.hyper_mod_mask
    } else {
        0 as ::core::ffi::c_uint
    };
    result |= if mask & RP_SUPER_MASK as ::core::ffi::c_uint != 0 {
        rp_modifier_info.super_mod_mask
    } else {
        0 as ::core::ffi::c_uint
    };
    return result;
}
static mut use_xkb: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn init_xkb() {
    let mut error: ::core::ffi::c_int = 0;
    let mut event: ::core::ffi::c_int = 0;
    let mut major: ::core::ffi::c_int = 0;
    let mut minor: ::core::ffi::c_int = 0;
    let mut opcode: ::core::ffi::c_int = 0;
    major = XkbMajorVersion;
    minor = XkbMajorVersion;
    use_xkb = XkbLibraryVersion(&raw mut major, &raw mut minor);
    if use_xkb == 0 {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"input.c\0" as *const u8 as *const ::core::ffi::c_char,
            94 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Not using XKB, compile and load time version mismatch:\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        fflush(stdout);
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"input.c\0" as *const u8 as *const ::core::ffi::c_char,
            96 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b" (%d, %d) vs. (%d, %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            major,
            minor,
        );
        fflush(stdout);
        return;
    }
    use_xkb = XkbQueryExtension(
        dpy,
        &raw mut opcode,
        &raw mut event,
        &raw mut error,
        &raw mut major,
        &raw mut minor,
    );
    use_xkb == 0;
}
#[no_mangle]
pub unsafe extern "C" fn keycode_to_keysym(
    mut dpy_0: *mut Display,
    mut kc: KeyCode,
    mut group: ::core::ffi::c_int,
    mut level: ::core::ffi::c_int,
) -> KeySym {
    if use_xkb != 0 {
        return XkbKeycodeToKeysym(dpy_0, kc, group, level);
    }
    return XKeycodeToKeysym(dpy_0, kc, level);
}
#[no_mangle]
pub unsafe extern "C" fn update_modifier_map() {
    let mut modmasks: [::core::ffi::c_uint; 5] = [
        Mod1Mask as ::core::ffi::c_uint,
        Mod2Mask as ::core::ffi::c_uint,
        Mod3Mask as ::core::ffi::c_uint,
        Mod4Mask as ::core::ffi::c_uint,
        Mod5Mask as ::core::ffi::c_uint,
    ];
    let mut row: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut found_alt_or_meta: ::core::ffi::c_int = 0;
    let mut mods: *mut XModifierKeymap = ::core::ptr::null_mut::<XModifierKeymap>();
    let mut min_code: ::core::ffi::c_int = 0;
    let mut max_code: ::core::ffi::c_int = 0;
    let mut syms_per_code: ::core::ffi::c_int = 0;
    let mut syms: *mut KeySym = ::core::ptr::null_mut::<KeySym>();
    rp_modifier_info.meta_mod_mask = 0 as ::core::ffi::c_uint;
    rp_modifier_info.alt_mod_mask = 0 as ::core::ffi::c_uint;
    rp_modifier_info.super_mod_mask = 0 as ::core::ffi::c_uint;
    rp_modifier_info.hyper_mod_mask = 0 as ::core::ffi::c_uint;
    rp_modifier_info.num_lock_mask = 0 as ::core::ffi::c_uint;
    rp_modifier_info.scroll_lock_mask = 0 as ::core::ffi::c_uint;
    XDisplayKeycodes(dpy, &raw mut min_code, &raw mut max_code);
    syms = XGetKeyboardMapping(
        dpy,
        min_code as KeyCode,
        max_code - min_code + 1 as ::core::ffi::c_int,
        &raw mut syms_per_code,
    );
    mods = XGetModifierMapping(dpy);
    row = 3 as ::core::ffi::c_int;
    while row < 8 as ::core::ffi::c_int {
        found_alt_or_meta = 0 as ::core::ffi::c_int;
        col = 0 as ::core::ffi::c_int;
        while col < (*mods).max_keypermod {
            let mut code: KeyCode = *(*mods)
                .modifiermap
                .offset((row * (*mods).max_keypermod + col) as isize);
            if !(code as ::core::ffi::c_int == 0 as ::core::ffi::c_int) {
                let mut code_col: ::core::ffi::c_int = 0;
                code_col = 0 as ::core::ffi::c_int;
                while code_col < syms_per_code {
                    let mut sym: ::core::ffi::c_int = *syms.offset(
                        ((code as ::core::ffi::c_int - min_code) * syms_per_code + code_col)
                            as isize,
                    ) as ::core::ffi::c_int;
                    match sym {
                        XK_Meta_L | XK_Meta_R => {
                            found_alt_or_meta = 1 as ::core::ffi::c_int;
                            rp_modifier_info.meta_mod_mask |=
                                modmasks[(row - 3 as ::core::ffi::c_int) as usize];
                        }
                        XK_Alt_L | XK_Alt_R => {
                            found_alt_or_meta = 1 as ::core::ffi::c_int;
                            rp_modifier_info.alt_mod_mask |=
                                modmasks[(row - 3 as ::core::ffi::c_int) as usize];
                        }
                        XK_Super_L | XK_Super_R => {
                            if found_alt_or_meta == 0 {
                                rp_modifier_info.super_mod_mask |=
                                    modmasks[(row - 3 as ::core::ffi::c_int) as usize];
                            }
                            code_col = syms_per_code;
                            col = (*mods).max_keypermod;
                        }
                        XK_Hyper_L | XK_Hyper_R => {
                            if found_alt_or_meta == 0 {
                                rp_modifier_info.hyper_mod_mask |=
                                    modmasks[(row - 3 as ::core::ffi::c_int) as usize];
                            }
                            code_col = syms_per_code;
                            col = (*mods).max_keypermod;
                        }
                        XK_Num_Lock => {
                            rp_modifier_info.num_lock_mask |=
                                modmasks[(row - 3 as ::core::ffi::c_int) as usize];
                        }
                        XK_Scroll_Lock => {
                            rp_modifier_info.scroll_lock_mask |=
                                modmasks[(row - 3 as ::core::ffi::c_int) as usize];
                        }
                        _ => {}
                    }
                    code_col += 1;
                }
            }
            col += 1;
        }
        row += 1;
    }
    if rp_modifier_info.meta_mod_mask == 0 {
        rp_modifier_info.meta_mod_mask = rp_modifier_info.alt_mod_mask;
        rp_modifier_info.alt_mod_mask = 0 as ::core::ffi::c_uint;
    }
    if rp_modifier_info.alt_mod_mask & rp_modifier_info.meta_mod_mask != 0 {
        rp_modifier_info.alt_mod_mask &= !rp_modifier_info.meta_mod_mask;
    }
    XFree(syms as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    XFreeModifiermap(mods);
}
unsafe extern "C" fn keysym_to_keycode_mod(
    mut keysym: KeySym,
    mut code: *mut KeyCode,
    mut mod_0: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut lower: KeySym = 0;
    let mut upper: KeySym = 0;
    *mod_0 = 0 as ::core::ffi::c_uint;
    *code = XKeysymToKeycode(dpy, keysym);
    lower = keycode_to_keysym(dpy, *code, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int);
    upper = keycode_to_keysym(dpy, *code, 0 as ::core::ffi::c_int, 1 as ::core::ffi::c_int);
    if upper == keysym && lower != keysym {
        *mod_0 = ShiftMask as ::core::ffi::c_uint;
    }
    return (*code as ::core::ffi::c_int != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn grab_key(
    mut keysym: KeySym,
    mut modifiers: ::core::ffi::c_uint,
    mut grab_window: Window,
) {
    let mut mod_list: [::core::ffi::c_uint; 8] = [0; 8];
    let mut i: ::core::ffi::c_int = 0;
    let mut keycode: KeyCode = 0;
    let mut mod_0: ::core::ffi::c_uint = 0;
    modifiers = rp_mask_to_x11_mask(modifiers);
    if keysym_to_keycode_mod(keysym, &raw mut keycode, &raw mut mod_0) == 0 {
        return;
    }
    modifiers |= mod_0;
    mod_list[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_uint;
    mod_list[1 as ::core::ffi::c_int as usize] = LockMask as ::core::ffi::c_uint;
    mod_list[2 as ::core::ffi::c_int as usize] = rp_modifier_info.num_lock_mask;
    mod_list[3 as ::core::ffi::c_int as usize] =
        mod_list[1 as ::core::ffi::c_int as usize] | mod_list[2 as ::core::ffi::c_int as usize];
    mod_list[4 as ::core::ffi::c_int as usize] = rp_modifier_info.scroll_lock_mask;
    mod_list[5 as ::core::ffi::c_int as usize] =
        mod_list[1 as ::core::ffi::c_int as usize] | mod_list[4 as ::core::ffi::c_int as usize];
    mod_list[6 as ::core::ffi::c_int as usize] =
        mod_list[2 as ::core::ffi::c_int as usize] | mod_list[4 as ::core::ffi::c_int as usize];
    mod_list[7 as ::core::ffi::c_int as usize] = mod_list[1 as ::core::ffi::c_int as usize]
        | mod_list[2 as ::core::ffi::c_int as usize]
        | mod_list[4 as ::core::ffi::c_int as usize];
    i = 0 as ::core::ffi::c_int;
    while i < 8 as ::core::ffi::c_int {
        XGrabKey(
            dpy,
            keycode as ::core::ffi::c_int,
            modifiers | mod_list[i as usize],
            grab_window,
            True,
            GrabModeAsync,
            GrabModeAsync,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn keysym_to_string(
    mut keysym: KeySym,
    mut modifier: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_char {
    let mut name: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    name = sbuf_new(0 as size_t);
    if modifier & RP_SHIFT_MASK as ::core::ffi::c_uint != 0 {
        sbuf_concat(name, b"S-\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if modifier & RP_CONTROL_MASK as ::core::ffi::c_uint != 0 {
        sbuf_concat(name, b"C-\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if modifier & RP_META_MASK as ::core::ffi::c_uint != 0 {
        sbuf_concat(name, b"M-\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if modifier & RP_ALT_MASK as ::core::ffi::c_uint != 0 {
        sbuf_concat(name, b"A-\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if modifier & RP_HYPER_MASK as ::core::ffi::c_uint != 0 {
        sbuf_concat(name, b"H-\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if modifier & RP_SUPER_MASK as ::core::ffi::c_uint != 0 {
        sbuf_concat(name, b"s-\0" as *const u8 as *const ::core::ffi::c_char);
    }
    tmp = XKeysymToString(keysym);
    if tmp.is_null() {
        tmp = b"NULL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    sbuf_concat(name, tmp);
    return sbuf_free_struct(name);
}
#[no_mangle]
pub unsafe extern "C" fn cook_keycode(
    mut ev: *mut XKeyEvent,
    mut keysym: *mut KeySym,
    mut mod_0: *mut ::core::ffi::c_uint,
    mut keysym_name: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
    mut ignore_bad_mods: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut nbytes: ::core::ffi::c_int = 0;
    let mut shift: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lower: KeySym = 0;
    let mut upper: KeySym = 0;
    if ignore_bad_mods != 0 {
        (*ev).state &= !(LockMask as ::core::ffi::c_uint
            | rp_modifier_info.num_lock_mask
            | rp_modifier_info.scroll_lock_mask);
    }
    if len > 0 as ::core::ffi::c_int {
        len -= 1;
    }
    nbytes = XLookupString(
        ev,
        keysym_name,
        len,
        keysym,
        ::core::ptr::null_mut::<XComposeStatus>(),
    );
    if !keysym_name.is_null() {
        *keysym_name.offset(nbytes as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    if (*ev).state & ShiftMask as ::core::ffi::c_uint != 0 {
        lower = keycode_to_keysym(
            dpy,
            (*ev).keycode as KeyCode,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
        );
        upper = keycode_to_keysym(
            dpy,
            (*ev).keycode as KeyCode,
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
        if lower == upper {
            shift = ShiftMask;
        }
    }
    *mod_0 = (*ev).state;
    *mod_0 &= rp_modifier_info.meta_mod_mask
        | rp_modifier_info.alt_mod_mask
        | rp_modifier_info.hyper_mod_mask
        | rp_modifier_info.super_mod_mask
        | ControlMask as ::core::ffi::c_uint
        | shift as ::core::ffi::c_uint;
    return nbytes;
}
#[no_mangle]
pub unsafe extern "C" fn read_any_key() {
    let mut buffer: [::core::ffi::c_char; 513] = [0; 513];
    let mut mod_0: ::core::ffi::c_uint = 0;
    let mut c: KeySym = 0;
    read_single_key(
        &raw mut c,
        &raw mut mod_0,
        &raw mut buffer as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn read_single_key(
    mut keysym: *mut KeySym,
    mut modifiers: *mut ::core::ffi::c_uint,
    mut keysym_name: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut focus: Window = 0;
    let mut revert: ::core::ffi::c_int = 0;
    let mut nbytes: ::core::ffi::c_int = 0;
    XGetInputFocus(dpy, &raw mut focus, &raw mut revert);
    set_window_focus((*rp_current_screen).key_window);
    nbytes = read_key(keysym, modifiers, keysym_name, len);
    set_window_focus(focus);
    return nbytes;
}
#[no_mangle]
pub unsafe extern "C" fn read_key(
    mut keysym: *mut KeySym,
    mut modifiers: *mut ::core::ffi::c_uint,
    mut keysym_name: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ev: XEvent = _XEvent { type_0: 0 };
    let mut nbytes: ::core::ffi::c_int = 0;
    loop {
        XMaskEvent(
            dpy,
            KeyPressMask | KeyRelease as ::core::ffi::c_long,
            &raw mut ev,
        );
        *modifiers = ev.xkey.state;
        nbytes = cook_keycode(
            &raw mut ev.xkey,
            keysym,
            modifiers,
            keysym_name,
            len,
            0 as ::core::ffi::c_int,
        );
        if !(*keysym >= XK_Shift_L as KeySym && *keysym <= XK_Hyper_R as KeySym
            || *keysym >= XK_ISO_Lock as KeySym && *keysym <= XK_ISO_Level5_Lock as KeySym
            || *keysym == XK_Mode_switch as KeySym
            || *keysym == XK_Num_Lock as KeySym
            || ev.xkey.type_0 == KeyRelease)
        {
            break;
        }
    }
    return nbytes;
}
unsafe extern "C" fn update_input_window(mut s: *mut rp_screen, mut line: *mut rp_input_line) {
    let mut prompt_width: ::core::ffi::c_int = 0;
    let mut input_width: ::core::ffi::c_int = 0;
    let mut total_width: ::core::ffi::c_int = 0;
    let mut char_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut height: ::core::ffi::c_int = 0;
    let mut lgc: GC = ::core::ptr::null_mut::<_XGC>();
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
    prompt_width = rp_text_width(s, (*line).prompt, -(1 as ::core::ffi::c_int));
    input_width = rp_text_width(s, (*line).buffer, (*line).length as ::core::ffi::c_int);
    total_width = defaults.bar_x_padding * 2 as ::core::ffi::c_int
        + prompt_width
        + input_width
        + rp_font_width;
    height = (*(*s).xft_font).ascent
        + (*(*s).xft_font).descent
        + defaults.bar_y_padding * 2 as ::core::ffi::c_int;
    if defaults.utf8_locale != 0
        && *(*line).buffer.offset((*line).position as isize) as ::core::ffi::c_int
            & 0xc0 as ::core::ffi::c_int
            == 0xc0 as ::core::ffi::c_int
    {
        loop {
            char_len += 1;
            if !(defaults.utf8_locale != 0
                && *(*line)
                    .buffer
                    .offset((*line).position.wrapping_add(char_len as size_t) as isize)
                    as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    == 0x80 as ::core::ffi::c_int)
            {
                break;
            }
        }
    } else {
        char_len = 1 as ::core::ffi::c_int;
    }
    if total_width < defaults.input_window_size + prompt_width {
        total_width = defaults.input_window_size + prompt_width;
    }
    XMoveResizeWindow(
        dpy,
        (*s).input_window,
        bar_x(s, total_width),
        bar_y(s, height),
        total_width as ::core::ffi::c_uint,
        ((*(*s).xft_font).ascent
            + (*(*s).xft_font).descent
            + defaults.bar_y_padding * 2 as ::core::ffi::c_int) as ::core::ffi::c_uint,
    );
    XClearWindow(dpy, (*s).input_window);
    XSync(dpy, False);
    rp_draw_string(
        s,
        (*s).input_window as Drawable,
        STYLE_NORMAL,
        defaults.bar_x_padding,
        defaults.bar_y_padding + (*(*s).xft_font).ascent,
        (*line).prompt,
        -(1 as ::core::ffi::c_int),
    );
    rp_draw_string(
        s,
        (*s).input_window as Drawable,
        STYLE_NORMAL,
        defaults.bar_x_padding + prompt_width,
        defaults.bar_y_padding + (*(*s).xft_font).ascent,
        (*line).buffer,
        (*line).length as ::core::ffi::c_int,
    );
    gcv.function = GXxor;
    gcv.foreground = rp_glob_screen.fg_color ^ rp_glob_screen.bg_color;
    lgc = XCreateGC(
        dpy,
        (*s).input_window as Drawable,
        (GCFunction | GCForeground) as ::core::ffi::c_ulong,
        &raw mut gcv,
    );
    XFillRectangle(
        dpy,
        (*s).input_window as Drawable,
        lgc,
        defaults.bar_x_padding
            + prompt_width
            + rp_text_width(s, (*line).buffer, (*line).position as ::core::ffi::c_int),
        defaults.bar_y_padding,
        rp_text_width(
            s,
            (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char,
            char_len,
        ) as ::core::ffi::c_uint,
        ((*(*s).xft_font).ascent + (*(*s).xft_font).descent) as ::core::ffi::c_uint,
    );
    XFlush(dpy);
    XFreeGC(dpy, lgc);
}
#[no_mangle]
pub unsafe extern "C" fn ring_bell() {
    let mut lgc: GC = ::core::ptr::null_mut::<_XGC>();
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
    let mut attr: XWindowAttributes = XWindowAttributes {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
        border_width: 0,
        depth: 0,
        visual: ::core::ptr::null_mut::<Visual>(),
        root: 0,
        class: 0,
        bit_gravity: 0,
        win_gravity: 0,
        backing_store: 0,
        backing_planes: 0,
        backing_pixel: 0,
        save_under: 0,
        colormap: 0,
        map_installed: 0,
        map_state: 0,
        all_event_masks: 0,
        your_event_mask: 0,
        do_not_propagate_mask: 0,
        override_redirect: 0,
        screen: ::core::ptr::null_mut::<Screen>(),
    };
    let mut s: *mut rp_screen = rp_current_screen;
    XGetWindowAttributes(dpy, (*s).input_window, &raw mut attr);
    gcv.function = GXxor;
    gcv.foreground = rp_glob_screen.fg_color ^ rp_glob_screen.bg_color;
    lgc = XCreateGC(
        dpy,
        (*s).input_window as Drawable,
        (GCFunction | GCForeground) as ::core::ffi::c_ulong,
        &raw mut gcv,
    );
    XFillRectangle(
        dpy,
        (*s).input_window as Drawable,
        lgc,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        attr.width as ::core::ffi::c_uint,
        attr.height as ::core::ffi::c_uint,
    );
    XFlush(dpy);
    usleep(15000 as __useconds_t);
    XFillRectangle(
        dpy,
        (*s).input_window as Drawable,
        lgc,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        attr.width as ::core::ffi::c_uint,
        attr.height as ::core::ffi::c_uint,
    );
    XFlush(dpy);
    XFreeGC(dpy, lgc);
}
#[no_mangle]
pub unsafe extern "C" fn get_input(
    mut prompt: *mut ::core::ffi::c_char,
    mut history_id: ::core::ffi::c_int,
    mut fn_0: completion_fn,
) -> *mut ::core::ffi::c_char {
    return get_more_input(
        prompt,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        history_id,
        BASIC,
        fn_0,
    );
}
#[no_mangle]
pub unsafe extern "C" fn get_more_input(
    mut prompt: *mut ::core::ffi::c_char,
    mut preinput: *mut ::core::ffi::c_char,
    mut history_id: ::core::ffi::c_int,
    mut style: completion_styles,
    mut compl_fn: completion_fn,
) -> *mut ::core::ffi::c_char {
    let mut keysym_buf: [::core::ffi::c_char; 513] = [0; 513];
    let mut s: *mut rp_screen = rp_current_screen;
    let mut ch: KeySym = 0;
    let mut modifier: ::core::ffi::c_uint = 0;
    let mut line: *mut rp_input_line = ::core::ptr::null_mut::<rp_input_line>();
    let mut final_input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut status: edit_status = EDIT_INSERT;
    let mut focus: Window = 0;
    let mut revert: ::core::ffi::c_int = 0;
    let mut done: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    history_reset();
    line = input_line_new(prompt, preinput, history_id, style, compl_fn);
    hide_bar(s);
    if !current_window().is_null() {
        XUninstallColormap(dpy, (*current_window()).colormap);
    }
    XInstallColormap(dpy, (*s).def_cmap);
    XMapWindow(dpy, (*s).input_window);
    XRaiseWindow(dpy, (*s).input_window);
    XClearWindow(dpy, (*s).input_window);
    XGetInputFocus(dpy, &raw mut focus, &raw mut revert);
    set_window_focus((*s).input_window);
    XSync(dpy, False);
    update_input_window(s, line);
    while done == 0 {
        read_key(
            &raw mut ch,
            &raw mut modifier,
            &raw mut keysym_buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as ::core::ffi::c_int,
        );
        modifier = x11_mask_to_rp_mask(modifier);
        status = execute_edit_action(
            line,
            ch,
            modifier,
            &raw mut keysym_buf as *mut ::core::ffi::c_char,
        );
        match status as ::core::ffi::c_uint {
            3 | 1 | 0 | 2 => {
                if status as ::core::ffi::c_uint
                    != EDIT_COMPLETE as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*(*line).compl).virgin = 1 as ::core::ffi::c_ushort;
                }
                update_input_window(s, line);
            }
            6 => {
                ring_bell();
            }
            4 => {
                final_input = ::core::ptr::null_mut::<::core::ffi::c_char>();
                done = 1 as ::core::ffi::c_int;
            }
            5 => {
                final_input = xstrdup((*line).buffer);
                done = 1 as ::core::ffi::c_int;
            }
            _ => {
                printf(
                    b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                    b"input.c\0" as *const u8 as *const ::core::ffi::c_char,
                    597 as ::core::ffi::c_int,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                );
                printf(
                    b"Unhandled status %d; this is a *BUG*\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    status as ::core::ffi::c_uint,
                );
                fflush(stdout);
                exit(EXIT_FAILURE);
            }
        }
    }
    input_line_free(line);
    set_window_focus(focus);
    XUnmapWindow(dpy, (*s).input_window);
    if !current_window().is_null() {
        XUninstallColormap(dpy, (*s).def_cmap);
        XInstallColormap(dpy, (*current_window()).colormap);
    }
    return final_input;
}
