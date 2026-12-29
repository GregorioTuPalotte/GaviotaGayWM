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
    pub type _XftDraw;
    fn free(__ptr: *mut ::core::ffi::c_void);
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn XFetchBytes(_: *mut Display, _: *mut ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn XGetSelectionOwner(_: *mut Display, _: Atom) -> Window;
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
    fn XCheckTypedWindowEvent(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: *mut XEvent,
    ) -> ::core::ffi::c_int;
    fn XConvertSelection(
        _: *mut Display,
        _: Atom,
        _: Atom,
        _: Atom,
        _: Window,
        _: Time,
    ) -> ::core::ffi::c_int;
    fn XDeleteProperty(_: *mut Display, _: Window, _: Atom) -> ::core::ffi::c_int;
    fn XFree(_: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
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
    fn XSetInputFocus(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: Time,
    ) -> ::core::ffi::c_int;
    fn XSetSelectionOwner(_: *mut Display, _: Atom, _: Window, _: Time) -> ::core::ffi::c_int;
    fn XftDrawCreate(
        dpy_0: *mut Display,
        drawable: Drawable,
        visual: *mut Visual,
        colormap: Colormap,
    ) -> *mut XftDraw;
    fn XftDrawDestroy(draw: *mut XftDraw);
    fn XftDrawString8(
        draw: *mut XftDraw,
        color: *const XftColor,
        pub_0: *mut XftFont,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        string: *const FcChar8,
        len: ::core::ffi::c_int,
    );
    fn XftDrawStringUtf8(
        draw: *mut XftDraw,
        color: *const XftColor,
        pub_0: *mut XftFont,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        string: *const FcChar8,
        len: ::core::ffi::c_int,
    );
    fn XftTextExtents8(
        dpy_0: *mut Display,
        pub_0: *mut XftFont,
        string: *const FcChar8,
        len: ::core::ffi::c_int,
        extents: *mut XGlyphInfo,
    );
    fn XftTextExtentsUtf8(
        dpy_0: *mut Display,
        pub_0: *mut XftFont,
        string: *const FcChar8,
        len: ::core::ffi::c_int,
        extents: *mut XGlyphInfo,
    );
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free(b: *mut sbuf);
    fn sbuf_free_struct(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_nconcat(
        b: *mut sbuf,
        str: *const ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn usleep(__useconds: __useconds_t) -> ::core::ffi::c_int;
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
pub type Cursor = XID;
pub type Colormap = XID;
pub type KeySym = XID;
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
    pub min_aspect: C2RustUnnamed_1,
    pub max_aspect: C2RustUnnamed_1,
    pub base_width: ::core::ffi::c_int,
    pub base_height: ::core::ffi::c_int,
    pub win_gravity: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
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
pub type FcChar8 = ::core::ffi::c_uchar;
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
pub struct _XGlyphInfo {
    pub width: ::core::ffi::c_ushort,
    pub height: ::core::ffi::c_ushort,
    pub x: ::core::ffi::c_short,
    pub y: ::core::ffi::c_short,
    pub xOff: ::core::ffi::c_short,
    pub yOff: ::core::ffi::c_short,
}
pub type XGlyphInfo = _XGlyphInfo;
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
pub type XftDraw = _XftDraw;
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
pub struct rp_key {
    pub sym: KeySym,
    pub state: ::core::ffi::c_uint,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_hook_db_entry {
    pub name: *mut ::core::ffi::c_char,
    pub hook: *mut list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_xselection {
    pub text: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_int,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const None_0: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const PointerRoot: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
pub const AnyPropertyType: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const CurrentTime: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const SelectionNotify: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
pub const Success: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PropModeReplace: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XA_PRIMARY: Atom = 1 as ::core::ffi::c_int as Atom;
pub const XA_CUT_BUFFER0: Atom = 9 as ::core::ffi::c_int as Atom;
pub const True: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STYLE_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut alarm_signalled: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut kill_signalled: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut hup_signalled: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut chld_signalled: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut rat_x: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rat_y: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rat_visible: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut rp_exec_newwm: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut rp_font_ascent: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rp_font_descent: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rp_font_width: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut wm_name: Atom = 0;
#[no_mangle]
pub static mut wm_state: Atom = 0;
#[no_mangle]
pub static mut wm_change_state: Atom = 0;
#[no_mangle]
pub static mut wm_protocols: Atom = 0;
#[no_mangle]
pub static mut wm_delete: Atom = 0;
#[no_mangle]
pub static mut wm_take_focus: Atom = 0;
#[no_mangle]
pub static mut wm_colormaps: Atom = 0;
#[no_mangle]
pub static mut rp_command: Atom = 0;
#[no_mangle]
pub static mut rp_command_request: Atom = 0;
#[no_mangle]
pub static mut rp_command_result: Atom = 0;
#[no_mangle]
pub static mut rp_selection: Atom = 0;
#[no_mangle]
pub static mut xa_string: Atom = 0;
#[no_mangle]
pub static mut xa_compound_text: Atom = 0;
#[no_mangle]
pub static mut xa_utf8_string: Atom = 0;
#[no_mangle]
pub static mut _net_wm_pid: Atom = 0;
#[no_mangle]
pub static mut _net_supported: Atom = 0;
#[no_mangle]
pub static mut _net_wm_window_type: Atom = 0;
#[no_mangle]
pub static mut _net_wm_window_type_dialog: Atom = 0;
#[no_mangle]
pub static mut _net_wm_name: Atom = 0;
#[no_mangle]
pub static mut rp_screens: list_head = unsafe {
    list_head {
        next: &raw const rp_screens as *mut list_head,
        prev: &raw const rp_screens as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_current_screen: *mut rp_screen =
    ::core::ptr::null::<rp_screen>() as *mut rp_screen;
#[no_mangle]
pub static mut rp_glob_screen: rp_global_screen = rp_global_screen {
    root: 0,
    fg_color: 0,
    bg_color: 0,
    fw_color: 0,
    bw_color: 0,
    numset: ::core::ptr::null::<numset>() as *mut numset,
};
#[no_mangle]
pub static mut dpy: *mut Display = ::core::ptr::null::<Display>() as *mut Display;
#[no_mangle]
pub static mut rp_have_xrandr: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rp_current_group: *mut rp_group = ::core::ptr::null::<rp_group>() as *mut rp_group;
#[no_mangle]
pub static mut rp_groups: list_head = unsafe {
    list_head {
        next: &raw const rp_groups as *mut list_head,
        prev: &raw const rp_groups as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_children: list_head = unsafe {
    list_head {
        next: &raw const rp_children as *mut list_head,
        prev: &raw const rp_children as *mut list_head,
    }
};
#[no_mangle]
pub static mut defaults: rp_defaults = rp_defaults {
    win_gravity: 0,
    trans_gravity: 0,
    maxsize_gravity: 0,
    input_window_size: 0,
    window_border_width: 0,
    bar_x_padding: 0,
    bar_y_padding: 0,
    bar_location: 0,
    bar_timeout: 0,
    bar_border_width: 0,
    bar_in_padding: 0,
    frame_indicator_timeout: 0,
    frame_resize_unit: 0,
    padding_left: 0,
    padding_right: 0,
    padding_top: 0,
    padding_bottom: 0,
    font: ::core::ptr::null::<_XOC>() as *mut _XOC,
    font_string: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    utf8_locale: 0,
    fgcolor_string: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    bgcolor_string: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    fwcolor_string: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    bwcolor_string: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    wait_for_key_cursor: 0,
    window_fmt: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    info_fmt: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    win_name: 0,
    startup_message: 0,
    window_list_style: 0,
    warp: 0,
    history_size: 0,
    history_compaction: 0,
    history_expansion: 0,
    frame_selectors: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    maxundos: 0,
    top_kmap: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    frame_fmt: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
};
#[no_mangle]
pub static mut ignore_badwindow: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut myargv: *mut *mut ::core::ffi::c_char =
    ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut prefix_key: rp_key = rp_key { sym: 0, state: 0 };
#[no_mangle]
pub static mut rp_modifier_info: modifier_info = modifier_info {
    meta_mod_mask: 0,
    alt_mod_mask: 0,
    super_mod_mask: 0,
    hyper_mod_mask: 0,
    num_lock_mask: 0,
    scroll_lock_mask: 0,
};
#[no_mangle]
pub static mut rp_honour_transient_raise: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut rp_honour_normal_raise: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut rp_honour_transient_map: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut rp_honour_normal_map: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut rp_error_msg: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut rp_frame_numset: *mut numset = ::core::ptr::null::<numset>() as *mut numset;
#[no_mangle]
pub static mut selection: rp_xselection = rp_xselection {
    text: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    len: 0,
};
unsafe extern "C" fn x_export_selection() {
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    if &raw mut (*screen).node == &raw mut rp_screens {
        screen = ::core::ptr::null_mut::<rp_screen>();
    }
    if screen.is_null() {
        return;
    }
    XSetSelectionOwner(dpy, XA_PRIMARY, (*screen).key_window, CurrentTime as Time);
    if XGetSelectionOwner(dpy, XA_PRIMARY) != (*screen).key_window {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"globals.c\0" as *const u8 as *const ::core::ffi::c_char,
            109 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(b"can't get primary selection\0" as *const u8 as *const ::core::ffi::c_char);
        fflush(stdout);
    }
    XChangeProperty(
        dpy,
        (*screen).root,
        XA_CUT_BUFFER0,
        xa_string,
        8 as ::core::ffi::c_int,
        PropModeReplace,
        selection.text as *mut ::core::ffi::c_uchar,
        selection.len,
    );
}
#[no_mangle]
pub unsafe extern "C" fn set_nselection(
    mut txt: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    free(selection.text as *mut ::core::ffi::c_void);
    selection.text = xmalloc((len + 1 as ::core::ffi::c_int) as size_t) as *mut ::core::ffi::c_char;
    selection.len = len + 1 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < len {
        *selection.text.offset(i as isize) = *txt.offset(i as isize);
        i += 1;
    }
    *selection.text.offset(len as isize) = 0 as ::core::ffi::c_char;
    x_export_selection();
}
#[no_mangle]
pub unsafe extern "C" fn set_selection(mut txt: *mut ::core::ffi::c_char) {
    free(selection.text as *mut ::core::ffi::c_void);
    selection.text = xstrdup(txt);
    selection.len = strlen(txt) as ::core::ffi::c_int;
    x_export_selection();
}
unsafe extern "C" fn get_cut_buffer() -> *mut ::core::ffi::c_char {
    let mut nbytes: ::core::ffi::c_int = 0;
    let mut data: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    data = XFetchBytes(dpy, &raw mut nbytes);
    if !data.is_null() {
        let mut s: *mut sbuf = sbuf_new(0 as size_t);
        sbuf_nconcat(s, data, nbytes);
        XFree(data as *mut ::core::ffi::c_void);
        return sbuf_free_struct(s);
    } else {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    };
}
unsafe extern "C" fn get_primary_selection() -> *mut ::core::ffi::c_char {
    let mut nread: ::core::ffi::c_long = 0;
    let mut bytes_after: ::core::ffi::c_ulong = 0;
    let mut ct: XTextProperty = XTextProperty {
        value: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        encoding: 0,
        format: 0,
        nitems: 0,
    };
    let mut s: *mut sbuf = sbuf_new(0 as size_t);
    nread = 0 as ::core::ffi::c_long;
    bytes_after = 1 as ::core::ffi::c_ulong;
    while bytes_after > 0 as ::core::ffi::c_ulong {
        if XGetWindowProperty(
            dpy,
            (*rp_current_screen).input_window,
            rp_selection,
            nread / 4 as ::core::ffi::c_long,
            4096 as ::core::ffi::c_long,
            True,
            AnyPropertyType as Atom,
            &raw mut ct.encoding,
            &raw mut ct.format,
            &raw mut ct.nitems,
            &raw mut bytes_after,
            &raw mut ct.value,
        ) != Success
        {
            XFree(ct.value as *mut ::core::ffi::c_void);
            sbuf_free(s);
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if !ct.value.is_null() {
            sbuf_nconcat(
                s,
                ct.value as *const ::core::ffi::c_char,
                ct.nitems as ::core::ffi::c_int,
            );
            XFree(ct.value as *mut ::core::ffi::c_void);
        }
        nread = (nread as ::core::ffi::c_ulong).wrapping_add(ct.nitems) as ::core::ffi::c_long
            as ::core::ffi::c_long;
    }
    return sbuf_free_struct(s);
}
#[no_mangle]
pub unsafe extern "C" fn get_selection() -> *mut ::core::ffi::c_char {
    let mut property: Atom = 0;
    let mut ev: XEvent = _XEvent { type_0: 0 };
    let mut s: *mut rp_screen = rp_current_screen;
    let mut loops: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
    if !selection.text.is_null() {
        return xstrdup(selection.text);
    } else {
        XDeleteProperty(dpy, (*s).input_window, rp_selection);
        XConvertSelection(
            dpy,
            XA_PRIMARY,
            xa_string,
            rp_selection,
            (*s).input_window,
            CurrentTime as Time,
        );
        while XCheckTypedWindowEvent(dpy, (*s).input_window, SelectionNotify, &raw mut ev) == 0 {
            if loops == 0 as ::core::ffi::c_int {
                printf(
                    b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                    b"globals.c\0" as *const u8 as *const ::core::ffi::c_char,
                    217 as ::core::ffi::c_int,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                );
                printf(
                    b"selection request timed out\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fflush(stdout);
                return ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            usleep(10000 as __useconds_t);
            loops -= 1;
        }
        property = ev.xselection.property;
        if property != None_0 as Atom {
            return get_primary_selection();
        } else {
            return get_cut_buffer();
        }
    };
}
#[no_mangle]
pub static mut rp_key_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_key_hook as *mut list_head,
        prev: &raw const rp_key_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_switch_win_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_switch_win_hook as *mut list_head,
        prev: &raw const rp_switch_win_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_switch_frame_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_switch_frame_hook as *mut list_head,
        prev: &raw const rp_switch_frame_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_switch_group_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_switch_group_hook as *mut list_head,
        prev: &raw const rp_switch_group_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_switch_screen_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_switch_screen_hook as *mut list_head,
        prev: &raw const rp_switch_screen_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_quit_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_quit_hook as *mut list_head,
        prev: &raw const rp_quit_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_restart_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_restart_hook as *mut list_head,
        prev: &raw const rp_restart_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_delete_window_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_delete_window_hook as *mut list_head,
        prev: &raw const rp_delete_window_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_new_window_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_new_window_hook as *mut list_head,
        prev: &raw const rp_new_window_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_title_changed_hook: list_head = unsafe {
    list_head {
        next: &raw const rp_title_changed_hook as *mut list_head,
        prev: &raw const rp_title_changed_hook as *mut list_head,
    }
};
#[no_mangle]
pub static mut rp_hook_db: [rp_hook_db_entry; 11] = unsafe {
    [
        rp_hook_db_entry {
            name: b"key\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            hook: &raw const rp_key_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"switchwin\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_switch_win_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"switchframe\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_switch_frame_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"switchgroup\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_switch_group_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"switchscreen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_switch_screen_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"deletewindow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_delete_window_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"quit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            hook: &raw const rp_quit_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"restart\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_restart_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"newwindow\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_new_window_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: b"titlechanged\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            hook: &raw const rp_title_changed_hook as *mut list_head,
        },
        rp_hook_db_entry {
            name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            hook: ::core::ptr::null::<list_head>() as *mut list_head,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn set_rp_window_focus(mut win: *mut rp_window) {
    XSetInputFocus(
        dpy,
        (*win).w,
        PointerRoot as ::core::ffi::c_int,
        CurrentTime as Time,
    );
}
#[no_mangle]
pub unsafe extern "C" fn set_window_focus(mut window: Window) {
    XSetInputFocus(
        dpy,
        window,
        PointerRoot as ::core::ffi::c_int,
        CurrentTime as Time,
    );
}
#[no_mangle]
pub unsafe extern "C" fn rp_draw_string(
    mut s: *mut rp_screen,
    mut d: Drawable,
    mut style: ::core::ffi::c_int,
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut string: *mut ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
) {
    if length < 0 as ::core::ffi::c_int {
        length = strlen(string) as ::core::ffi::c_int;
    }
    if !(*s).xft_font.is_null() {
        let mut draw: *mut XftDraw = ::core::ptr::null_mut::<XftDraw>();
        draw = XftDrawCreate(
            dpy,
            d,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*s).screen_num as isize))
            .root_visual,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*s).screen_num as isize))
            .cmap,
        );
        if draw.is_null() {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"globals.c\0" as *const u8 as *const ::core::ffi::c_char,
                295 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"Failed to allocate XftDraw object\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(stdout);
            return;
        }
        if defaults.utf8_locale != 0 {
            XftDrawStringUtf8(
                draw,
                if style == STYLE_NORMAL {
                    &raw mut (*s).xft_fg_color
                } else {
                    &raw mut (*s).xft_bg_color
                },
                (*s).xft_font,
                x,
                y,
                string as *mut FcChar8,
                length,
            );
        } else {
            XftDrawString8(
                draw,
                if style == STYLE_NORMAL {
                    &raw mut (*s).xft_fg_color
                } else {
                    &raw mut (*s).xft_bg_color
                },
                (*s).xft_font,
                x,
                y,
                string as *mut FcChar8,
                length,
            );
        }
        XftDrawDestroy(draw);
    } else {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"globals.c\0" as *const u8 as *const ::core::ffi::c_char,
            314 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(b"No Xft font available.\n\0" as *const u8 as *const ::core::ffi::c_char);
        fflush(stdout);
    };
}
#[no_mangle]
pub unsafe extern "C" fn rp_text_width(
    mut s: *mut rp_screen,
    mut string: *mut ::core::ffi::c_char,
    mut count: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if count < 0 as ::core::ffi::c_int {
        count = strlen(string) as ::core::ffi::c_int;
    }
    if !(*s).xft_font.is_null() {
        let mut extents: XGlyphInfo = _XGlyphInfo {
            width: 0,
            height: 0,
            x: 0,
            y: 0,
            xOff: 0,
            yOff: 0,
        };
        if defaults.utf8_locale != 0 {
            XftTextExtentsUtf8(
                dpy,
                (*s).xft_font,
                string as *mut FcChar8,
                count,
                &raw mut extents,
            );
        } else {
            XftTextExtents8(
                dpy,
                (*s).xft_font,
                string as *mut FcChar8,
                count,
                &raw mut extents,
            );
        }
        return extents.xOff as ::core::ffi::c_int;
    }
    printf(
        b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
        b"globals.c\0" as *const u8 as *const ::core::ffi::c_char,
        338 as ::core::ffi::c_int,
        b"error\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(b"No Xft font available.\n\0" as *const u8 as *const ::core::ffi::c_char);
    fflush(stdout);
    return 0 as ::core::ffi::c_int;
}
