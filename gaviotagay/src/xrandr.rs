extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _XGC;
    pub type _XDisplay;
    pub type _XPrivate;
    pub type _XrmHashBucketRec;
    pub type _FcCharSet;
    pub type _FcPattern;
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    static mut rp_have_xrandr: ::core::ffi::c_int;
    static mut rp_screens: list_head;
    static mut dpy: *mut Display;
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn screen_update(
        s: *mut rp_screen,
        left: ::core::ffi::c_int,
        top: ::core::ffi::c_int,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
    );
    fn screen_sort();
    fn screen_add(rr_output: ::core::ffi::c_int) -> *mut rp_screen;
    fn screen_del(s: *mut rp_screen);
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn XRRQueryExtension(
        dpy_0: *mut Display,
        event_base_return: *mut ::core::ffi::c_int,
        error_base_return: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XRRQueryVersion(
        dpy_0: *mut Display,
        major_version_return: *mut ::core::ffi::c_int,
        minor_version_return: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XRRSelectInput(dpy_0: *mut Display, window: Window, mask: ::core::ffi::c_int);
    fn XRRGetScreenResources(dpy_0: *mut Display, window: Window) -> *mut XRRScreenResources;
    fn XRRFreeScreenResources(resources: *mut XRRScreenResources);
    fn XRRGetOutputInfo(
        dpy_0: *mut Display,
        resources: *mut XRRScreenResources,
        output: RROutput,
    ) -> *mut XRROutputInfo;
    fn XRRFreeOutputInfo(outputInfo: *mut XRROutputInfo);
    fn XRRGetCrtcInfo(
        dpy_0: *mut Display,
        resources: *mut XRRScreenResources,
        crtc: RRCrtc,
    ) -> *mut XRRCrtcInfo;
    fn XRRFreeCrtcInfo(crtcInfo: *mut XRRCrtcInfo);
    fn XRRGetScreenResourcesCurrent(dpy_0: *mut Display, window: Window)
        -> *mut XRRScreenResources;
    fn XRRGetOutputPrimary(dpy_0: *mut Display, window: Window) -> RROutput;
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
pub type Time = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Drawable = XID;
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
    pub data: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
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
pub type XRRScreenResources = _XRRScreenResources;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XRRScreenResources {
    pub timestamp: Time,
    pub configTimestamp: Time,
    pub ncrtc: ::core::ffi::c_int,
    pub crtcs: *mut RRCrtc,
    pub noutput: ::core::ffi::c_int,
    pub outputs: *mut RROutput,
    pub nmode: ::core::ffi::c_int,
    pub modes: *mut XRRModeInfo,
}
pub type XRRModeInfo = _XRRModeInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XRRModeInfo {
    pub id: RRMode,
    pub width: ::core::ffi::c_uint,
    pub height: ::core::ffi::c_uint,
    pub dotClock: ::core::ffi::c_ulong,
    pub hSyncStart: ::core::ffi::c_uint,
    pub hSyncEnd: ::core::ffi::c_uint,
    pub hTotal: ::core::ffi::c_uint,
    pub hSkew: ::core::ffi::c_uint,
    pub vSyncStart: ::core::ffi::c_uint,
    pub vSyncEnd: ::core::ffi::c_uint,
    pub vTotal: ::core::ffi::c_uint,
    pub name: *mut ::core::ffi::c_char,
    pub nameLength: ::core::ffi::c_uint,
    pub modeFlags: XRRModeFlags,
}
pub type XRRModeFlags = ::core::ffi::c_ulong;
pub type RRMode = XID;
pub type RROutput = XID;
pub type RRCrtc = XID;
pub type XRROutputInfo = _XRROutputInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XRROutputInfo {
    pub timestamp: Time,
    pub crtc: RRCrtc,
    pub name: *mut ::core::ffi::c_char,
    pub nameLen: ::core::ffi::c_int,
    pub mm_width: ::core::ffi::c_ulong,
    pub mm_height: ::core::ffi::c_ulong,
    pub connection: Connection,
    pub subpixel_order: SubpixelOrder,
    pub ncrtc: ::core::ffi::c_int,
    pub crtcs: *mut RRCrtc,
    pub nclone: ::core::ffi::c_int,
    pub clones: *mut RROutput,
    pub nmode: ::core::ffi::c_int,
    pub npreferred: ::core::ffi::c_int,
    pub modes: *mut RRMode,
}
pub type SubpixelOrder = ::core::ffi::c_ushort;
pub type Connection = ::core::ffi::c_ushort;
pub type XRRCrtcInfo = _XRRCrtcInfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _XRRCrtcInfo {
    pub timestamp: Time,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_uint,
    pub height: ::core::ffi::c_uint,
    pub mode: RRMode,
    pub rotation: Rotation,
    pub noutput: ::core::ffi::c_int,
    pub outputs: *mut RROutput,
    pub rotations: Rotation,
    pub npossible: ::core::ffi::c_int,
    pub possible: *mut RROutput,
}
pub type Rotation = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XRRCrtcChangeNotifyEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub subtype: ::core::ffi::c_int,
    pub crtc: RRCrtc,
    pub mode: RRMode,
    pub rotation: Rotation,
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_uint,
    pub height: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XRROutputChangeNotifyEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub subtype: ::core::ffi::c_int,
    pub output: RROutput,
    pub crtc: RRCrtc,
    pub mode: RRMode,
    pub rotation: Rotation,
    pub connection: Connection,
    pub subpixel_order: SubpixelOrder,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XRRNotifyEvent {
    pub type_0: ::core::ffi::c_int,
    pub serial: ::core::ffi::c_ulong,
    pub send_event: ::core::ffi::c_int,
    pub display: *mut Display,
    pub window: Window,
    pub subtype: ::core::ffi::c_int,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const RRCrtcChangeNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 1 as ::core::ffi::c_int;
pub const RROutputChangeNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 2 as ::core::ffi::c_int;
pub const RRNotify: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const RRNotify_CrtcChange: ::core::ffi::c_int = 0;
pub const RRNotify_OutputChange: ::core::ffi::c_int = 1;
pub const RRNotify_OutputProperty: ::core::ffi::c_int = 2;
pub const RR_Rotate_90: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const RR_Rotate_270: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
static mut xrandr_evbase: ::core::ffi::c_int = 0;
pub const XRANDR_MAJOR: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XRANDR_MINOR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn init_xrandr() {
    let mut errbase: ::core::ffi::c_int = 0;
    let mut major: ::core::ffi::c_int = 0;
    let mut minor: ::core::ffi::c_int = 0;
    if XRRQueryExtension(dpy, &raw mut xrandr_evbase, &raw mut errbase) == 0 {
        return;
    }
    if XRRQueryVersion(dpy, &raw mut major, &raw mut minor) == 0 as ::core::ffi::c_int {
        return;
    }
    if major != XRANDR_MAJOR || major == XRANDR_MAJOR && minor < XRANDR_MINOR {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"xrandr.c\0" as *const u8 as *const ::core::ffi::c_char,
            46 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Xrandr version %d.%d is not supported\n\0" as *const u8 as *const ::core::ffi::c_char,
            major,
            minor,
        );
        fflush(stdout);
        return;
    }
    XRRSelectInput(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*(dpy as _XPrivDisplay)).default_screen as isize))
        .root,
        (RRCrtcChangeNotifyMask | RROutputChangeNotifyMask) as ::core::ffi::c_int,
    );
    rp_have_xrandr = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn xrandr_query_screen(
    mut screen_count: *mut ::core::ffi::c_int,
) -> *mut ::core::ffi::c_int {
    let mut res: *mut XRRScreenResources = ::core::ptr::null_mut::<XRRScreenResources>();
    let mut outinfo: *mut XRROutputInfo = ::core::ptr::null_mut::<XRROutputInfo>();
    let mut output_array: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    res = XRRGetScreenResources(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*(dpy as _XPrivDisplay)).default_screen as isize))
        .root,
    );
    output_array = xmalloc(
        ((*res).noutput as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < (*res).noutput {
        outinfo = XRRGetOutputInfo(dpy, res, *(*res).outputs.offset(i as isize));
        if !((*outinfo).crtc == 0) {
            *output_array.offset(count as isize) =
                *(*res).outputs.offset(i as isize) as ::core::ffi::c_int;
            count += 1;
            XRRFreeOutputInfo(outinfo);
        }
        i += 1;
    }
    *screen_count = count;
    XRRFreeScreenResources(res);
    return output_array;
}
unsafe extern "C" fn xrandr_screen_output(mut rr_output: ::core::ffi::c_int) -> *mut rp_screen {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if (*cur).xrandr.output == rr_output {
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
unsafe extern "C" fn xrandr_screen_crtc(mut rr_crtc: ::core::ffi::c_int) -> *mut rp_screen {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if (*cur).xrandr.crtc == rr_crtc {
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
pub unsafe extern "C" fn xrandr_is_primary(mut screen: *mut rp_screen) -> ::core::ffi::c_int {
    return (*screen).xrandr.primary;
}
#[no_mangle]
pub unsafe extern "C" fn xrandr_fill_screen(
    mut rr_output: ::core::ffi::c_int,
    mut screen: *mut rp_screen,
) {
    let mut res: *mut XRRScreenResources = ::core::ptr::null_mut::<XRRScreenResources>();
    let mut outinfo: *mut XRROutputInfo = ::core::ptr::null_mut::<XRROutputInfo>();
    let mut crtinfo: *mut XRRCrtcInfo = ::core::ptr::null_mut::<XRRCrtcInfo>();
    let mut primary: RROutput = 0;
    res = XRRGetScreenResourcesCurrent(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*(dpy as _XPrivDisplay)).default_screen as isize))
        .root,
    );
    outinfo = XRRGetOutputInfo(dpy, res, rr_output as RROutput);
    if !((*outinfo).crtc == 0) {
        crtinfo = XRRGetCrtcInfo(dpy, res, (*outinfo).crtc);
        if !crtinfo.is_null() {
            primary = XRRGetOutputPrimary(
                dpy,
                (*(*(dpy as _XPrivDisplay))
                    .screens
                    .offset((*(dpy as _XPrivDisplay)).default_screen as isize))
                .root,
            );
            if rr_output as RROutput == primary {
                (*screen).xrandr.primary = 1 as ::core::ffi::c_int;
            } else {
                (*screen).xrandr.primary = 0 as ::core::ffi::c_int;
            }
            (*screen).xrandr.name = sbuf_new(0 as size_t) as *mut sbuf;
            sbuf_concat((*screen).xrandr.name as *mut sbuf, (*outinfo).name);
            (*screen).xrandr.output = rr_output;
            (*screen).xrandr.crtc = (*outinfo).crtc as ::core::ffi::c_int;
            (*screen).left = (*crtinfo).x;
            (*screen).top = (*crtinfo).y;
            (*screen).width = (*crtinfo).width as ::core::ffi::c_int;
            (*screen).height = (*crtinfo).height as ::core::ffi::c_int;
            XRRFreeCrtcInfo(crtinfo);
        }
        XRRFreeOutputInfo(outinfo);
    }
    XRRFreeScreenResources(res);
}
unsafe extern "C" fn xrandr_output_change(mut ev: *mut XRROutputChangeNotifyEvent) {
    let mut res: *mut XRRScreenResources = ::core::ptr::null_mut::<XRRScreenResources>();
    let mut outinfo: *mut XRROutputInfo = ::core::ptr::null_mut::<XRROutputInfo>();
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    res = XRRGetScreenResourcesCurrent(
        dpy,
        (*(*(dpy as _XPrivDisplay))
            .screens
            .offset((*(dpy as _XPrivDisplay)).default_screen as isize))
        .root,
    );
    outinfo = XRRGetOutputInfo(dpy, res, (*ev).output);
    screen = xrandr_screen_output((*ev).output as ::core::ffi::c_int);
    if screen.is_null() && (*outinfo).crtc != 0 {
        screen = screen_add((*ev).output as ::core::ffi::c_int);
        screen_sort();
    } else if !screen.is_null() && (*outinfo).crtc == 0 {
        screen_del(screen);
    }
    XRRFreeOutputInfo(outinfo);
    XRRFreeScreenResources(res);
}
unsafe extern "C" fn xrandr_crtc_change(mut ev: *mut XRRCrtcChangeNotifyEvent) {
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if (*ev).crtc == 0 || (*ev).width == 0 || (*ev).height == 0 {
        return;
    }
    screen = xrandr_screen_crtc((*ev).crtc as ::core::ffi::c_int);
    if screen.is_null() {
        return;
    }
    if (*ev).rotation as ::core::ffi::c_int == RR_Rotate_90
        || (*ev).rotation as ::core::ffi::c_int == RR_Rotate_270
    {
        screen_update(
            screen,
            (*ev).x,
            (*ev).y,
            (*ev).height as ::core::ffi::c_int,
            (*ev).width as ::core::ffi::c_int,
        );
    } else {
        screen_update(
            screen,
            (*ev).x,
            (*ev).y,
            (*ev).width as ::core::ffi::c_int,
            (*ev).height as ::core::ffi::c_int,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn xrandr_notify(mut ev: *mut XEvent) {
    let mut n_event: *mut XRRNotifyEvent = ::core::ptr::null_mut::<XRRNotifyEvent>();
    let mut o_event: *mut XRROutputChangeNotifyEvent =
        ::core::ptr::null_mut::<XRROutputChangeNotifyEvent>();
    let mut c_event: *mut XRRCrtcChangeNotifyEvent =
        ::core::ptr::null_mut::<XRRCrtcChangeNotifyEvent>();
    if (*ev).type_0 != xrandr_evbase + RRNotify {
        return;
    }
    n_event = ev as *mut XRRNotifyEvent;
    match (*n_event).subtype {
        RRNotify_OutputChange => {
            o_event = ev as *mut XRROutputChangeNotifyEvent;
            xrandr_output_change(o_event);
        }
        RRNotify_CrtcChange => {
            c_event = ev as *mut XRRCrtcChangeNotifyEvent;
            xrandr_crtc_change(c_event);
        }
        RRNotify_OutputProperty | _ => {}
    };
}
