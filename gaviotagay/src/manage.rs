extern "C" {
    pub type _XGC;
    pub type _XDisplay;
    pub type _XOC;
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn XFreeStringList(_: *mut *mut ::core::ffi::c_char);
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
    fn XGetWindowAttributes(
        _: *mut Display,
        _: Window,
        _: *mut XWindowAttributes,
    ) -> ::core::ffi::c_int;
    fn XLowerWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XMapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XMoveResizeWindow(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XQueryTree(
        _: *mut Display,
        _: Window,
        _: *mut Window,
        _: *mut Window,
        _: *mut *mut Window,
        _: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XRaiseWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XRemoveFromSaveSet(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XResizeWindow(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XSelectInput(_: *mut Display, _: Window, _: ::core::ffi::c_long) -> ::core::ffi::c_int;
    fn XSendEvent(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_long,
        _: *mut XEvent,
    ) -> ::core::ffi::c_int;
    fn XSetWindowBorder(_: *mut Display, _: Window, _: ::core::ffi::c_ulong) -> ::core::ffi::c_int;
    fn XSetWindowBorderWidth(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XSync(_: *mut Display, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XUngrabKey(
        _: *mut Display,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: Window,
    ) -> ::core::ffi::c_int;
    fn XUnmapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XAllocClassHint() -> *mut XClassHint;
    fn XGetClassHint(_: *mut Display, _: Window, _: *mut XClassHint) -> ::core::ffi::c_int;
    fn XGetWMName(_: *mut Display, _: Window, _: *mut XTextProperty) -> ::core::ffi::c_int;
    fn XGetWMNormalHints(
        _: *mut Display,
        _: Window,
        _: *mut XSizeHints,
        _: *mut ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
    fn XmbTextPropertyToTextList(
        display: *mut Display,
        text_prop: *const XTextProperty,
        list_return: *mut *mut *mut ::core::ffi::c_char,
        count_return: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Xutf8TextPropertyToTextList(
        display: *mut Display,
        text_prop: *const XTextProperty,
        list_return: *mut *mut *mut ::core::ffi::c_char,
        count_return: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn list_move_tail(list: *mut list_head, head: *mut list_head);
    fn list_del(entry: *mut list_head);
    fn numset_release(ns: *mut numset, n: ::core::ffi::c_int);
    fn numset_request(ns: *mut numset) -> ::core::ffi::c_int;
    fn find_keymap(name: *mut ::core::ffi::c_char) -> *mut rp_keymap;
    static mut defaults: rp_defaults;
    static mut rp_mapped_window: list_head;
    static mut rp_unmapped_window: list_head;
    static mut rp_screens: list_head;
    static mut rp_glob_screen: rp_global_screen;
    static mut dpy: *mut Display;
    static mut wm_state: Atom;
    static mut xa_string: Atom;
    static mut xa_compound_text: Atom;
    static mut xa_utf8_string: Atom;
    static mut _net_wm_window_type: Atom;
    static mut _net_wm_window_type_dialog: Atom;
    static mut _net_wm_name: Atom;
    static mut ignore_badwindow: ::core::ffi::c_int;
    static mut rp_honour_transient_map: ::core::ffi::c_int;
    static mut rp_honour_normal_map: ::core::ffi::c_int;
    static mut rp_window_numset: *mut numset;
    static mut rp_delete_window_hook: list_head;
    static mut rp_new_window_hook: list_head;
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free_struct(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_chop(b: *mut sbuf);
    fn free_window(w: *mut rp_window);
    fn add_to_window_list(s: *mut rp_screen, w: Window) -> *mut rp_window;
    fn set_active_window(win: *mut rp_window);
    fn update_window_gravity(win: *mut rp_window);
    fn window_name(win: *mut rp_window) -> *mut ::core::ffi::c_char;
    fn find_window_number(n: ::core::ffi::c_int) -> *mut rp_window;
    fn insert_into_list(win: *mut rp_window, list: *mut list_head);
    fn win_get_frame(win: *mut rp_window) -> *mut rp_frame;
    fn show_rudeness_msg(win: *mut rp_window, raised: ::core::ffi::c_int);
    fn grab_key(keysym: KeySym, modifiers: ::core::ffi::c_uint, grab_window: Window);
    fn find_windows_frame(win: *mut rp_window) -> *mut rp_frame;
    fn current_window() -> *mut rp_window;
    fn find_screen_by_attr(w: XWindowAttributes) -> *mut rp_screen;
    fn is_rp_window(w: Window) -> ::core::ffi::c_int;
    fn groups_del_window(win: *mut rp_window);
    fn groups_map_window(win: *mut rp_window);
    fn groups_unmap_window(win: *mut rp_window);
    fn hook_run(hook: *mut list_head);
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
}
pub type XID = ::core::ffi::c_ulong;
pub type Atom = ::core::ffi::c_ulong;
pub type VisualID = ::core::ffi::c_ulong;
pub type Time = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Drawable = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type KeySym = XID;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type size_t = usize;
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
pub struct XTextProperty {
    pub value: *mut ::core::ffi::c_uchar,
    pub encoding: Atom,
    pub format: ::core::ffi::c_int,
    pub nitems: ::core::ffi::c_ulong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XClassHint {
    pub res_name: *mut ::core::ffi::c_char,
    pub res_class: *mut ::core::ffi::c_char,
}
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
pub struct rp_action {
    pub key: KeySym,
    pub state: ::core::ffi::c_uint,
    pub data: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_keymap {
    pub name: *mut ::core::ffi::c_char,
    pub actions: *mut rp_action,
    pub actions_last: ::core::ffi::c_int,
    pub actions_size: ::core::ffi::c_int,
    pub node: list_head,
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
pub const None_0: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const AnyKey: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const StructureNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 17 as ::core::ffi::c_int;
pub const FocusChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 21 as ::core::ffi::c_int;
pub const PropertyChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 22 as ::core::ffi::c_int;
pub const ColormapChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 23 as ::core::ffi::c_int;
pub const ConfigureNotify: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const AnyModifier: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 15 as ::core::ffi::c_int;
pub const Success: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NorthWestGravity: ::core::ffi::c_int = 1;
pub const NorthGravity: ::core::ffi::c_int = 2;
pub const NorthEastGravity: ::core::ffi::c_int = 3;
pub const WestGravity: ::core::ffi::c_int = 4;
pub const CenterGravity: ::core::ffi::c_int = 5;
pub const EastGravity: ::core::ffi::c_int = 6;
pub const SouthWestGravity: ::core::ffi::c_int = 7;
pub const SouthGravity: ::core::ffi::c_int = 8;
pub const SouthEastGravity: ::core::ffi::c_int = 9;
pub const IsUnmapped: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IsViewable: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PropModeReplace: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XA_ATOM: Atom = 4 as ::core::ffi::c_int as Atom;
pub const True: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PMaxSize: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 5 as ::core::ffi::c_int;
pub const PResizeInc: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 6 as ::core::ffi::c_int;
pub const PAspect: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 7 as ::core::ffi::c_int;
pub const WithdrawnState: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NormalState: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IconicState: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EXIT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WIN_EVENTS: ::core::ffi::c_long =
    StructureNotifyMask | PropertyChangeMask | ColormapChangeMask | FocusChangeMask;
pub const EMPTY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut unmanaged_window_list: *mut *mut ::core::ffi::c_char =
    ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
static mut num_unmanaged_windows: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn clear_unmanaged_list() {
    if !unmanaged_window_list.is_null() {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < num_unmanaged_windows {
            free(*unmanaged_window_list.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
        free(unmanaged_window_list as *mut ::core::ffi::c_void);
        unmanaged_window_list = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
    num_unmanaged_windows = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn list_unmanaged_windows() -> *mut ::core::ffi::c_char {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !unmanaged_window_list.is_null() {
        let mut buf: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        let mut i: ::core::ffi::c_int = 0;
        buf = sbuf_new(0 as size_t);
        i = 0 as ::core::ffi::c_int;
        while i < num_unmanaged_windows {
            sbuf_concat(buf, *unmanaged_window_list.offset(i as isize));
            sbuf_concat(buf, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            i += 1;
        }
        sbuf_chop(buf);
        tmp = sbuf_free_struct(buf);
    }
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn add_unmanaged_window(mut name: *mut ::core::ffi::c_char) {
    let mut tmp: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    if name.is_null() {
        return;
    }
    tmp = xmalloc(
        ((num_unmanaged_windows + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    if !unmanaged_window_list.is_null() {
        memcpy(
            tmp as *mut ::core::ffi::c_void,
            unmanaged_window_list as *const ::core::ffi::c_void,
            (num_unmanaged_windows as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t),
        );
        free(unmanaged_window_list as *mut ::core::ffi::c_void);
    }
    let ref mut fresh0 = *tmp.offset(num_unmanaged_windows as isize);
    *fresh0 = xstrdup(name);
    num_unmanaged_windows += 1;
    unmanaged_window_list = tmp;
}
#[no_mangle]
pub unsafe extern "C" fn grab_top_level_keys(mut w: Window) {
    let mut map: *mut rp_keymap = find_keymap(defaults.top_kmap);
    let mut i: ::core::ffi::c_int = 0;
    if map.is_null() {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"manage.c\0" as *const u8 as *const ::core::ffi::c_char,
            112 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Unable to find %s level keymap\n\0" as *const u8 as *const ::core::ffi::c_char,
            defaults.top_kmap,
        );
        fflush(stdout);
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*map).actions_last {
        grab_key(
            (*(*map).actions.offset(i as isize)).key,
            (*(*map).actions.offset(i as isize)).state,
            w,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ungrab_top_level_keys(mut w: Window) {
    XUngrabKey(
        dpy,
        AnyKey as ::core::ffi::c_int,
        AnyModifier as ::core::ffi::c_uint,
        w,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ungrab_keys_all_wins() {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*cur).node != &raw mut rp_mapped_window {
        ungrab_top_level_keys((*cur).w);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
}
#[no_mangle]
pub unsafe extern "C" fn grab_keys_all_wins() {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*cur).node != &raw mut rp_mapped_window {
        grab_top_level_keys((*cur).w);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
}
#[no_mangle]
pub unsafe extern "C" fn update_normal_hints(mut win: *mut rp_window) {
    let mut supplied: ::core::ffi::c_long = 0;
    XGetWMNormalHints(dpy, (*win).w, (*win).hints, &raw mut supplied);
}
unsafe extern "C" fn get_wmname(mut w: Window) -> *mut ::core::ffi::c_char {
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut text_prop: XTextProperty = XTextProperty {
        value: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        encoding: 0,
        format: 0,
        nitems: 0,
    };
    let mut ret: ::core::ffi::c_int = None_0 as ::core::ffi::c_int;
    let mut n: ::core::ffi::c_int = 0;
    let mut cl: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    if defaults.utf8_locale != 0 {
        let mut type_0: Atom = None_0 as Atom;
        let mut nitems: ::core::ffi::c_ulong = 0;
        let mut bytes_after: ::core::ffi::c_ulong = 0;
        let mut format: ::core::ffi::c_int = 0;
        let mut val: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
        ret = XGetWindowProperty(
            dpy,
            w,
            _net_wm_name,
            0 as ::core::ffi::c_long,
            40 as ::core::ffi::c_long,
            False,
            xa_utf8_string,
            &raw mut type_0,
            &raw mut format,
            &raw mut nitems,
            &raw mut bytes_after,
            &raw mut val,
        );
        if ret == Success
            && type_0 == xa_utf8_string
            && format == 8 as ::core::ffi::c_int
            && nitems > 0 as ::core::ffi::c_ulong
        {
            name = xstrdup(val as *mut ::core::ffi::c_char);
            XFree(val as *mut ::core::ffi::c_void);
            return name;
        }
        if ret == Success && !val.is_null() {
            XFree(val as *mut ::core::ffi::c_void);
        }
    }
    if XGetWMName(dpy, w, &raw mut text_prop) == 0 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !(text_prop.encoding == xa_string) {
        if !(text_prop.encoding == xa_compound_text) {
            text_prop.encoding == xa_utf8_string;
        }
    }
    if defaults.utf8_locale != 0 && text_prop.encoding == xa_utf8_string {
        ret = Xutf8TextPropertyToTextList(dpy, &raw mut text_prop, &raw mut cl, &raw mut n);
    } else {
        ret = XmbTextPropertyToTextList(dpy, &raw mut text_prop, &raw mut cl, &raw mut n);
    }
    if ret == Success && !cl.is_null() && n > 0 as ::core::ffi::c_int {
        name = xstrdup(*cl.offset(0 as ::core::ffi::c_int as isize));
        XFreeStringList(cl);
    } else if !text_prop.value.is_null() {
        name = xstrdup(text_prop.value as *mut ::core::ffi::c_char);
        XFree(text_prop.value as *mut ::core::ffi::c_void);
    }
    name.is_null();
    return name;
}
unsafe extern "C" fn get_class_hints(mut w: Window) -> *mut XClassHint {
    let mut class: *mut XClassHint = ::core::ptr::null_mut::<XClassHint>();
    class = XAllocClassHint();
    if class.is_null() {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"manage.c\0" as *const u8 as *const ::core::ffi::c_char,
            280 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Not enough memory for WM_CLASS structure.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        fflush(stdout);
        exit(EXIT_FAILURE);
    }
    XGetClassHint(dpy, w, class);
    return class;
}
#[no_mangle]
pub unsafe extern "C" fn update_window_name(mut win: *mut rp_window) -> ::core::ffi::c_int {
    let mut newstr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut changed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut class: *mut XClassHint = ::core::ptr::null_mut::<XClassHint>();
    newstr = get_wmname((*win).w);
    if !newstr.is_null() {
        changed = (changed != 0 || (*win).wm_name.is_null() || strcmp(newstr, (*win).wm_name) != 0)
            as ::core::ffi::c_int;
        free((*win).wm_name as *mut ::core::ffi::c_void);
        (*win).wm_name = newstr;
    }
    class = get_class_hints((*win).w);
    if !(*class).res_class.is_null()
        && ((*win).res_class.is_null() || strcmp((*class).res_class, (*win).res_class) != 0)
    {
        changed = 1 as ::core::ffi::c_int;
        free((*win).res_class as *mut ::core::ffi::c_void);
        (*win).res_class = xstrdup((*class).res_class);
    }
    if !(*class).res_name.is_null()
        && ((*win).res_name.is_null() || strcmp((*class).res_name, (*win).res_name) != 0)
    {
        changed = 1 as ::core::ffi::c_int;
        free((*win).res_name as *mut ::core::ffi::c_void);
        (*win).res_name = xstrdup((*class).res_name);
    }
    XFree((*class).res_name as *mut ::core::ffi::c_void);
    XFree((*class).res_class as *mut ::core::ffi::c_void);
    XFree(class as *mut ::core::ffi::c_void);
    return changed;
}
#[no_mangle]
pub unsafe extern "C" fn send_configure(
    mut w: Window,
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut width: ::core::ffi::c_int,
    mut height: ::core::ffi::c_int,
    mut border: ::core::ffi::c_int,
) {
    let mut ce: XConfigureEvent = XConfigureEvent {
        type_0: 0,
        serial: 0,
        send_event: 0,
        display: ::core::ptr::null_mut::<Display>(),
        event: 0,
        window: 0,
        x: 0,
        y: 0,
        width: 0,
        height: 0,
        border_width: 0,
        above: 0,
        override_redirect: 0,
    };
    ce.type_0 = ConfigureNotify;
    ce.event = w;
    ce.window = w;
    ce.x = x;
    ce.y = y;
    ce.width = width;
    ce.height = height;
    ce.border_width = border;
    ce.above = None_0 as Window;
    ce.override_redirect = 0 as ::core::ffi::c_int;
    XSendEvent(
        dpy,
        w,
        False,
        StructureNotifyMask,
        &raw mut ce as *mut XEvent,
    );
}
#[no_mangle]
pub unsafe extern "C" fn window_is_transient(mut win: *mut rp_window) -> ::core::ffi::c_int {
    return ((*win).transient != 0
        || (*(*win).hints).flags & PAspect != 0
        || (*(*win).hints).flags & PMaxSize != 0
            && ((*(*win).hints).max_width < (*(*win).scr).width
                || (*(*win).hints).max_height < (*(*win).scr).height))
        as ::core::ffi::c_int;
}
unsafe extern "C" fn get_net_wm_window_type(mut win: *mut rp_window) -> Atom {
    let mut type_0: Atom = 0;
    let mut window_type: Atom = None_0 as Atom;
    let mut format: ::core::ffi::c_int = 0;
    let mut nitems: ::core::ffi::c_ulong = 0;
    let mut bytes_left: ::core::ffi::c_ulong = 0;
    let mut data: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    if win.is_null() {
        return None_0 as Atom;
    }
    if XGetWindowProperty(
        dpy,
        (*win).w,
        _net_wm_window_type,
        0 as ::core::ffi::c_long,
        1 as ::core::ffi::c_long,
        False,
        XA_ATOM,
        &raw mut type_0,
        &raw mut format,
        &raw mut nitems,
        &raw mut bytes_left,
        &raw mut data,
    ) == Success
        && nitems > 0 as ::core::ffi::c_ulong
    {
        window_type = *(data as *mut Atom);
        XFree(data as *mut ::core::ffi::c_void);
    }
    return window_type;
}
#[no_mangle]
pub unsafe extern "C" fn update_window_information(mut win: *mut rp_window) {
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
    update_window_name(win);
    update_normal_hints(win);
    XGetWindowAttributes(dpy, (*win).w, &raw mut attr);
    (*win).colormap = attr.colormap;
    (*win).x = attr.x;
    (*win).y = attr.y;
    (*win).width = attr.width;
    (*win).height = attr.height;
    (*win).border = attr.border_width;
    (*win).transient = XGetTransientForHint(dpy, (*win).w, &raw mut (*win).transient_for);
    if get_net_wm_window_type(win) == _net_wm_window_type_dialog {
        (*win).transient = 1 as ::core::ffi::c_int;
    }
    update_window_gravity(win);
}
#[no_mangle]
pub unsafe extern "C" fn unmanage(mut w: *mut rp_window) {
    list_del(&raw mut (*w).node);
    groups_del_window(w);
    free_window(w);
}
#[no_mangle]
pub unsafe extern "C" fn scanwins() {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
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
    let mut i: ::core::ffi::c_uint = 0;
    let mut nwins: ::core::ffi::c_uint = 0;
    let mut dw1: Window = 0;
    let mut dw2: Window = 0;
    let mut wins: *mut Window = ::core::ptr::null_mut::<Window>();
    XQueryTree(
        dpy,
        rp_glob_screen.root,
        &raw mut dw1,
        &raw mut dw2,
        &raw mut wins,
        &raw mut nwins,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < nwins {
        let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
        XGetWindowAttributes(dpy, *wins.offset(i as isize), &raw mut attr);
        if !(is_rp_window(*wins.offset(i as isize)) != 0
            || attr.override_redirect == True
            || unmanaged_window(*wins.offset(i as isize)) != 0)
        {
            screen = find_screen_by_attr(attr);
            if screen.is_null() {
                screen = ({
                    let mut __mptr: *const list_head = rp_screens.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(176 as ::core::ffi::c_ulong as isize))
                        as *mut rp_screen
                }) as *mut rp_screen;
                if &raw mut (*screen).node == &raw mut rp_screens {
                    screen = ::core::ptr::null_mut::<rp_screen>();
                }
            }
            win = add_to_window_list(screen, *wins.offset(i as isize));
            if attr.map_state == IsViewable
                || attr.map_state == IsUnmapped
                    && get_state(win) == IconicState as ::core::ffi::c_long
            {
                map_window(win);
            }
        }
        i = i.wrapping_add(1);
    }
    XFree(wins as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn unmanaged_window(mut w: Window) -> ::core::ffi::c_int {
    let mut wname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    if unmanaged_window_list.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    wname = get_wmname(w);
    if wname.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < num_unmanaged_windows {
        if strcmp(*unmanaged_window_list.offset(i as isize), wname) == 0 {
            free(wname as *mut ::core::ffi::c_void);
            return 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
    free(wname as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn set_state(mut win: *mut rp_window, mut state: ::core::ffi::c_int) {
    let mut data: [::core::ffi::c_long; 2] = [0; 2];
    (*win).state = state;
    data[0 as ::core::ffi::c_int as usize] = (*win).state as ::core::ffi::c_long;
    data[1 as ::core::ffi::c_int as usize] = None_0;
    XChangeProperty(
        dpy,
        (*win).w,
        wm_state,
        wm_state,
        32 as ::core::ffi::c_int,
        PropModeReplace,
        &raw mut data as *mut ::core::ffi::c_long as *mut ::core::ffi::c_uchar,
        2 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn get_state(mut win: *mut rp_window) -> ::core::ffi::c_long {
    let mut state: ::core::ffi::c_long = WithdrawnState as ::core::ffi::c_long;
    let mut type_0: Atom = 0;
    let mut format: ::core::ffi::c_int = 0;
    let mut nitems: ::core::ffi::c_ulong = 0;
    let mut bytes_left: ::core::ffi::c_ulong = 0;
    let mut data: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    if win.is_null() {
        return state;
    }
    if XGetWindowProperty(
        dpy,
        (*win).w,
        wm_state,
        0 as ::core::ffi::c_long,
        2 as ::core::ffi::c_long,
        False,
        wm_state,
        &raw mut type_0,
        &raw mut format,
        &raw mut nitems,
        &raw mut bytes_left,
        &raw mut data,
    ) == Success
        && nitems > 0 as ::core::ffi::c_ulong
    {
        state = *(data as *mut ::core::ffi::c_long);
        XFree(data as *mut ::core::ffi::c_void);
    }
    return state;
}
unsafe extern "C" fn move_window(mut win: *mut rp_window) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    if (*win).frame_number == EMPTY {
        return;
    }
    frame = win_get_frame(win);
    match (*win).gravity {
        NorthWestGravity | WestGravity | SouthWestGravity => {
            (*win).x = (*frame).x;
        }
        NorthGravity | CenterGravity | SouthGravity => {
            (*win).x = (*frame).x
                + ((*frame).width - (*win).border * 2 as ::core::ffi::c_int)
                    / 2 as ::core::ffi::c_int
                - (*win).width / 2 as ::core::ffi::c_int;
        }
        NorthEastGravity | EastGravity | SouthEastGravity => {
            (*win).x = (*frame).x + (*frame).width - (*win).width - (*win).border;
        }
        _ => {}
    }
    match (*win).gravity {
        NorthEastGravity | NorthGravity | NorthWestGravity => {
            (*win).y = (*frame).y;
        }
        EastGravity | CenterGravity | WestGravity => {
            (*win).y = (*frame).y
                + ((*frame).height - (*win).border * 2 as ::core::ffi::c_int)
                    / 2 as ::core::ffi::c_int
                - (*win).height / 2 as ::core::ffi::c_int;
        }
        SouthEastGravity | SouthGravity | SouthWestGravity => {
            (*win).y = (*frame).y + (*frame).height - (*win).height - (*win).border;
        }
        _ => {}
    };
}
unsafe extern "C" fn maximize_transient(mut win: *mut rp_window) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut maxx: ::core::ffi::c_int = 0;
    let mut maxy: ::core::ffi::c_int = 0;
    frame = win_get_frame(win);
    if frame.is_null() {
        return;
    }
    (*win).border = defaults.window_border_width;
    maxx = (*win).width;
    maxy = (*win).height;
    if !frame.is_null() {
        if maxx + (*win).border * 2 as ::core::ffi::c_int > (*frame).width {
            maxx = (*frame).width - (*win).border * 2 as ::core::ffi::c_int;
        }
        if maxy + (*win).border * 2 as ::core::ffi::c_int > (*frame).height {
            maxy = (*frame).height - (*win).border * 2 as ::core::ffi::c_int;
        }
    }
    if (*(*win).hints).flags & PResizeInc != 0 {
        let mut amount: ::core::ffi::c_int = 0;
        let mut delta: ::core::ffi::c_int = 0;
        if (*(*win).hints).width_inc != 0 {
            amount = maxx - (*win).width;
            delta = amount % (*(*win).hints).width_inc;
            amount -= delta;
            if amount < 0 as ::core::ffi::c_int && delta != 0 {
                amount -= (*(*win).hints).width_inc;
            }
            maxx = amount + (*win).width;
        }
        if (*(*win).hints).height_inc != 0 {
            amount = maxy - (*win).height;
            delta = amount % (*(*win).hints).height_inc;
            amount -= delta;
            if amount < 0 as ::core::ffi::c_int && delta != 0 {
                amount -= (*(*win).hints).height_inc;
            }
            maxy = amount + (*win).height;
        }
    }
    (*win).width = maxx;
    (*win).height = maxy;
}
unsafe extern "C" fn maximize_normal(mut win: *mut rp_window) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut maxx: ::core::ffi::c_int = 0;
    let mut maxy: ::core::ffi::c_int = 0;
    frame = win_get_frame(win);
    if frame.is_null() {
        return;
    }
    (*win).border = defaults.window_border_width;
    if (*(*win).hints).flags & PMaxSize != 0 {
        maxx = (*(*win).hints).max_width;
        maxy = (*(*win).hints).max_height;
    } else {
        maxx = (*frame).width - (*win).border * 2 as ::core::ffi::c_int;
        maxy = (*frame).height - (*win).border * 2 as ::core::ffi::c_int;
    }
    if (*(*win).hints).flags & PAspect != 0 {
        let mut ratio: ::core::ffi::c_float =
            maxx as ::core::ffi::c_float / maxy as ::core::ffi::c_float;
        let mut min_ratio: ::core::ffi::c_float = (*(*win).hints).min_aspect.x
            as ::core::ffi::c_float
            / (*(*win).hints).min_aspect.y as ::core::ffi::c_float;
        let mut max_ratio: ::core::ffi::c_float = (*(*win).hints).max_aspect.x
            as ::core::ffi::c_float
            / (*(*win).hints).max_aspect.y as ::core::ffi::c_float;
        if ratio < min_ratio {
            maxy = (maxx as ::core::ffi::c_float / min_ratio) as ::core::ffi::c_int;
        } else if ratio > max_ratio {
            maxx = (maxy as ::core::ffi::c_float * max_ratio) as ::core::ffi::c_int;
        }
    }
    if !frame.is_null() {
        if maxx > (*frame).width {
            maxx = (*frame).width - (*win).border * 2 as ::core::ffi::c_int;
        }
        if maxy > (*frame).height {
            maxy = (*frame).height - (*win).border * 2 as ::core::ffi::c_int;
        }
    }
    if (*(*win).hints).flags & PResizeInc != 0 {
        let mut amount: ::core::ffi::c_int = 0;
        let mut delta: ::core::ffi::c_int = 0;
        if (*(*win).hints).width_inc != 0 {
            amount = maxx - (*win).width;
            delta = amount % (*(*win).hints).width_inc;
            if amount < 0 as ::core::ffi::c_int && delta != 0 {
                amount -= (*(*win).hints).width_inc;
            }
            amount -= delta;
            maxx = amount + (*win).width;
        }
        if (*(*win).hints).height_inc != 0 {
            amount = maxy - (*win).height;
            delta = amount % (*(*win).hints).height_inc;
            if amount < 0 as ::core::ffi::c_int && delta != 0 {
                amount -= (*(*win).hints).height_inc;
            }
            amount -= delta;
            maxy = amount + (*win).height;
        }
    }
    (*win).width = maxx;
    (*win).height = maxy;
}
#[no_mangle]
pub unsafe extern "C" fn maximize(mut win: *mut rp_window) {
    if win.is_null() {
        win = current_window();
    }
    if win.is_null() {
        return;
    }
    if (*win).transient != 0 {
        maximize_transient(win);
    } else {
        maximize_normal(win);
    }
    move_window(win);
    XMoveResizeWindow(
        dpy,
        (*win).w,
        (*(*win).scr).left + (*win).x,
        (*(*win).scr).top + (*win).y,
        (*win).width as ::core::ffi::c_uint,
        (*win).height as ::core::ffi::c_uint,
    );
    XSetWindowBorderWidth(dpy, (*win).w, (*win).border as ::core::ffi::c_uint);
    XSync(dpy, False);
}
#[no_mangle]
pub unsafe extern "C" fn force_maximize(mut win: *mut rp_window) {
    if win.is_null() {
        win = current_window();
    }
    if win.is_null() {
        return;
    }
    maximize_normal(win);
    move_window(win);
    if (*(*win).hints).flags & PResizeInc != 0 {
        XMoveResizeWindow(
            dpy,
            (*win).w,
            (*(*win).scr).left + (*win).x,
            (*(*win).scr).top + (*win).y,
            ((*win).width + (*(*win).hints).width_inc) as ::core::ffi::c_uint,
            ((*win).height + (*(*win).hints).height_inc) as ::core::ffi::c_uint,
        );
    } else {
        XResizeWindow(
            dpy,
            (*win).w,
            ((*win).width + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
            ((*win).height + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
        );
    }
    XSync(dpy, False);
    XMoveResizeWindow(
        dpy,
        (*win).w,
        (*(*win).scr).left + (*win).x,
        (*(*win).scr).top + (*win).y,
        (*win).width as ::core::ffi::c_uint,
        (*win).height as ::core::ffi::c_uint,
    );
    XSetWindowBorderWidth(dpy, (*win).w, (*win).border as ::core::ffi::c_uint);
    XSync(dpy, False);
}
#[no_mangle]
pub unsafe extern "C" fn map_window(mut win: *mut rp_window) {
    update_window_information(win);
    (*win).number = numset_request(rp_window_numset);
    grab_top_level_keys((*win).w);
    list_del(&raw mut (*win).node);
    insert_into_list(win, &raw mut rp_mapped_window);
    groups_map_window(win);
    (*win).last_access = 0 as ::core::ffi::c_int;
    set_state(win, IconicState);
    if rp_honour_transient_map != 0 && (*win).transient != 0
        || rp_honour_normal_map != 0 && (*win).transient == 0
    {
        set_active_window(win);
    } else {
        show_rudeness_msg(win, 0 as ::core::ffi::c_int);
    }
    hook_run(&raw mut rp_new_window_hook);
}
#[no_mangle]
pub unsafe extern "C" fn hide_window(mut win: *mut rp_window) {
    if win.is_null() {
        return;
    }
    (*win).frame_number = EMPTY;
    XSelectInput(
        dpy,
        (*win).w,
        WIN_EVENTS & !((1 as ::core::ffi::c_long) << 17 as ::core::ffi::c_int),
    );
    XUnmapWindow(dpy, (*win).w);
    XSelectInput(dpy, (*win).w, WIN_EVENTS);
    XSetWindowBorder(dpy, (*win).w, rp_glob_screen.bw_color);
    set_state(win, IconicState);
}
#[no_mangle]
pub unsafe extern "C" fn unhide_window(mut win: *mut rp_window) {
    if win.is_null() {
        return;
    }
    XRaiseWindow(dpy, (*win).w);
    if (*win).state != IconicState {
        return;
    }
    XMapWindow(dpy, (*win).w);
    set_state(win, NormalState);
}
#[no_mangle]
pub unsafe extern "C" fn unhide_all_windows() {
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    iter = rp_mapped_window.next;
    win = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    tmp = (*iter).next;
    while iter != &raw mut rp_mapped_window {
        unhide_window(win);
        iter = tmp;
        win = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
        tmp = (*iter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn unhide_window_below(mut win: *mut rp_window) {
    if win.is_null() {
        return;
    }
    XLowerWindow(dpy, (*win).w);
    if (*win).state != IconicState {
        return;
    }
    XMapWindow(dpy, (*win).w);
    set_state(win, NormalState);
}
#[no_mangle]
pub unsafe extern "C" fn withdraw_window(mut win: *mut rp_window) {
    if win.is_null() {
        return;
    }
    if (*win).number == -(1 as ::core::ffi::c_int) {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"manage.c\0" as *const u8 as *const ::core::ffi::c_char,
            933 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Attempting to withdraw '%s' with number -1!\n\0" as *const u8
                as *const ::core::ffi::c_char,
            window_name(win),
        );
        fflush(stdout);
    }
    numset_release(rp_window_numset, (*win).number);
    (*win).number = -(1 as ::core::ffi::c_int);
    list_move_tail(&raw mut (*win).node, &raw mut rp_unmapped_window);
    groups_unmap_window(win);
    ignore_badwindow += 1;
    XRemoveFromSaveSet(dpy, (*win).w);
    set_state(win, WithdrawnState);
    XSync(dpy, False);
    ignore_badwindow -= 1;
    hook_run(&raw mut rp_delete_window_hook);
}
#[no_mangle]
pub unsafe extern "C" fn hide_others(mut win: *mut rp_window) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if win.is_null() {
        return;
    }
    frame = find_windows_frame(win);
    if frame.is_null() {
        return;
    }
    cur = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*cur).node != &raw mut rp_mapped_window {
        if !(!find_windows_frame(cur).is_null()
            || (*cur).state != NormalState
            || (*cur).frame_number != (*frame).number)
        {
            hide_window(cur);
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
}
#[no_mangle]
pub unsafe extern "C" fn hide_screen_windows(mut s: *mut rp_screen) {
    let mut cur_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur_win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur_frame = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur_frame).node != &raw mut (*s).frames {
        cur_win = find_window_number((*cur_frame).win_number);
        hide_window(cur_win);
        cur_frame = ({
            let mut __mptr: *const list_head = (*cur_frame).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
}
