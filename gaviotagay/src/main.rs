extern "C" {
    pub type _XGC;
    pub type _XDisplay;
    pub type _XPrivate;
    pub type _XrmHashBucketRec;
    pub type _XOC;
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn XOpenDisplay(_: *const ::core::ffi::c_char) -> *mut Display;
    fn XInternAtom(_: *mut Display, _: *const ::core::ffi::c_char, _: ::core::ffi::c_int) -> Atom;
    fn XSetErrorHandler(_: XErrorHandler) -> XErrorHandler;
    fn XFreeStringList(_: *mut *mut ::core::ffi::c_char);
    fn XCloseDisplay(_: *mut Display) -> ::core::ffi::c_int;
    fn XGetErrorText(
        _: *mut Display,
        _: ::core::ffi::c_int,
        _: *mut ::core::ffi::c_char,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn XSetInputFocus(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: Time,
    ) -> ::core::ffi::c_int;
    fn XSupportsLocale() -> ::core::ffi::c_int;
    fn XSetLocaleModifiers(_: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn XCreateFontSet(
        _: *mut Display,
        _: *const ::core::ffi::c_char,
        _: *mut *mut *mut ::core::ffi::c_char,
        _: *mut ::core::ffi::c_int,
        _: *mut *mut ::core::ffi::c_char,
    ) -> XFontSet;
    fn XExtentsOfFontSet(_: XFontSet) -> *mut XFontSetExtents;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn vsnprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn fputc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn getline(
        __lineptr: *mut *mut ::core::ffi::c_char,
        __n: *mut size_t,
        __stream: *mut FILE,
    ) -> __ssize_t;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn putenv(__string: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn sigemptyset(__set: *mut sigset_t) -> ::core::ffi::c_int;
    fn sigaction(
        __sig: ::core::ffi::c_int,
        __act: *const sigaction,
        __oact: *mut sigaction,
    ) -> ::core::ffi::c_int;
    fn getuid() -> __uid_t;
    static mut optarg: *mut ::core::ffi::c_char;
    static mut optind: ::core::ffi::c_int;
    fn getopt_long(
        argc: ::core::ffi::c_int,
        argv: *const *mut ::core::ffi::c_char,
        shortopts: *const ::core::ffi::c_char,
        longopts: *const option,
        longind: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn waitpid(
        __pid: __pid_t,
        __stat_loc: *mut ::core::ffi::c_int,
        __options: ::core::ffi::c_int,
    ) -> __pid_t;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn setlocale(
        __category: ::core::ffi::c_int,
        __locale: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    fn list_del(entry: *mut list_head);
    fn numset_free(ns: *mut numset);
    fn clear_frame_undos();
    fn find_keymap(name: *mut ::core::ffi::c_char) -> *mut rp_keymap;
    fn init_user_commands();
    fn initialize_default_keybindings();
    fn command(interactive: ::core::ffi::c_int, data: *mut ::core::ffi::c_char) -> *mut cmdret;
    fn cmdret_free(ret: *mut cmdret);
    fn free_user_commands();
    fn free_aliases();
    fn free_keymaps();
    fn find_keybinding_by_action(
        action: *mut ::core::ffi::c_char,
        map: *mut rp_keymap,
    ) -> *mut rp_action;
    static mut rp_children: list_head;
    static mut defaults: rp_defaults;
    static mut rp_font_ascent: ::core::ffi::c_int;
    static mut rp_font_descent: ::core::ffi::c_int;
    static mut rp_font_width: ::core::ffi::c_int;
    static mut prefix_key: rp_key;
    static mut rp_screens: list_head;
    static mut rp_current_screen: *mut rp_screen;
    static mut dpy: *mut Display;
    static mut rp_command: Atom;
    static mut rp_command_request: Atom;
    static mut rp_command_result: Atom;
    static mut rp_selection: Atom;
    static mut wm_name: Atom;
    static mut wm_state: Atom;
    static mut wm_change_state: Atom;
    static mut wm_protocols: Atom;
    static mut wm_delete: Atom;
    static mut wm_take_focus: Atom;
    static mut wm_colormaps: Atom;
    static mut xa_string: Atom;
    static mut xa_compound_text: Atom;
    static mut xa_utf8_string: Atom;
    static mut _net_wm_pid: Atom;
    static mut _net_supported: Atom;
    static mut _net_wm_window_type: Atom;
    static mut _net_wm_window_type_dialog: Atom;
    static mut _net_wm_name: Atom;
    static mut myargv: *mut *mut ::core::ffi::c_char;
    static mut alarm_signalled: ::core::ffi::c_int;
    static mut kill_signalled: ::core::ffi::c_int;
    static mut hup_signalled: ::core::ffi::c_int;
    static mut chld_signalled: ::core::ffi::c_int;
    static mut rp_error_msg: *mut ::core::ffi::c_char;
    fn set_window_focus(window: Window);
    static mut rp_frame_numset: *mut numset;
    fn scanwins();
    fn init_window_stuff();
    fn free_window_stuff();
    fn marked_message_printf(
        mark_start: ::core::ffi::c_int,
        mark_end: ::core::ffi::c_int,
        fmt: *mut ::core::ffi::c_char,
        ...
    );
    fn free_bar();
    fn listen_for_events();
    fn keysym_to_string(keysym: KeySym, modifier: ::core::ffi::c_uint) -> *mut ::core::ffi::c_char;
    fn update_modifier_map();
    fn init_xkb();
    fn send_command(
        interactive: ::core::ffi::c_uchar,
        cmd: *mut ::core::ffi::c_uchar,
    ) -> ::core::ffi::c_int;
    fn current_window() -> *mut rp_window;
    fn init_frame_lists();
    fn init_screens();
    fn screen_free(s: *mut rp_screen);
    fn screen_free_final();
    fn init_groups();
    fn free_groups();
    fn history_load();
    fn history_save();
    fn init_xrandr();
    fn nl_langinfo(__item: nl_item) -> *mut ::core::ffi::c_char;
    fn getpwuid(__uid: __uid_t) -> *mut passwd;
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
pub type Atom = ::core::ffi::c_ulong;
pub type VisualID = ::core::ffi::c_ulong;
pub type Time = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type KeySym = XID;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type __clock_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sigset_t {
    pub __val: [::core::ffi::c_ulong; 16],
}
pub type sigset_t = __sigset_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XRectangle {
    pub x: ::core::ffi::c_short,
    pub y: ::core::ffi::c_short,
    pub width: ::core::ffi::c_ushort,
    pub height: ::core::ffi::c_ushort,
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
pub struct XFontSetExtents {
    pub max_ink_extent: XRectangle,
    pub max_logical_extent: XRectangle,
}
pub type XFontSet = *mut _XOC;
pub type XErrorHandler =
    Option<unsafe extern "C" fn(*mut Display, *mut XErrorEvent) -> ::core::ffi::c_int>;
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
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
pub type __sigval_t = sigval;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct siginfo_t {
    pub si_signo: ::core::ffi::c_int,
    pub si_errno: ::core::ffi::c_int,
    pub si_code: ::core::ffi::c_int,
    pub __pad0: ::core::ffi::c_int,
    pub _sifields: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub _pad: [::core::ffi::c_int; 28],
    pub _kill: C2RustUnnamed_10,
    pub _timer: C2RustUnnamed_9,
    pub _rt: C2RustUnnamed_8,
    pub _sigchld: C2RustUnnamed_7,
    pub _sigfault: C2RustUnnamed_4,
    pub _sigpoll: C2RustUnnamed_3,
    pub _sigsys: C2RustUnnamed_2,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub _call_addr: *mut ::core::ffi::c_void,
    pub _syscall: ::core::ffi::c_int,
    pub _arch: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub si_band: ::core::ffi::c_long,
    pub si_fd: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub si_addr: *mut ::core::ffi::c_void,
    pub si_addr_lsb: ::core::ffi::c_short,
    pub _bounds: C2RustUnnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_5 {
    pub _addr_bnd: C2RustUnnamed_6,
    pub _pkey: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_6 {
    pub _lower: *mut ::core::ffi::c_void,
    pub _upper: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_status: ::core::ffi::c_int,
    pub si_utime: __clock_t,
    pub si_stime: __clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub si_tid: ::core::ffi::c_int,
    pub si_overrun: ::core::ffi::c_int,
    pub si_sigval: __sigval_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub si_pid: __pid_t,
    pub si_uid: __uid_t,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigaction {
    pub __sigaction_handler: C2RustUnnamed_11,
    pub sa_mask: __sigset_t,
    pub sa_flags: ::core::ffi::c_int,
    pub sa_restorer: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_11 {
    pub sa_handler: __sighandler_t,
    pub sa_sigaction: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut siginfo_t, *mut ::core::ffi::c_void) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct option {
    pub name: *const ::core::ffi::c_char,
    pub has_arg: ::core::ffi::c_int,
    pub flag: *mut ::core::ffi::c_int,
    pub val: ::core::ffi::c_int,
}
pub type C2RustUnnamed_12 = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed_12 = 8;
pub const _ISpunct: C2RustUnnamed_12 = 4;
pub const _IScntrl: C2RustUnnamed_12 = 2;
pub const _ISblank: C2RustUnnamed_12 = 1;
pub const _ISgraph: C2RustUnnamed_12 = 32768;
pub const _ISprint: C2RustUnnamed_12 = 16384;
pub const _ISspace: C2RustUnnamed_12 = 8192;
pub const _ISxdigit: C2RustUnnamed_12 = 4096;
pub const _ISdigit: C2RustUnnamed_12 = 2048;
pub const _ISalpha: C2RustUnnamed_12 = 1024;
pub const _ISlower: C2RustUnnamed_12 = 512;
pub const _ISupper: C2RustUnnamed_12 = 256;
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
pub struct cmdret {
    pub output: *mut ::core::ffi::c_char,
    pub success: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct passwd {
    pub pw_name: *mut ::core::ffi::c_char,
    pub pw_passwd: *mut ::core::ffi::c_char,
    pub pw_uid: __uid_t,
    pub pw_gid: __gid_t,
    pub pw_gecos: *mut ::core::ffi::c_char,
    pub pw_dir: *mut ::core::ffi::c_char,
    pub pw_shell: *mut ::core::ffi::c_char,
}
pub type nl_item = ::core::ffi::c_int;
pub type C2RustUnnamed_13 = ::core::ffi::c_uint;
pub const _NL_NUM: C2RustUnnamed_13 = 786449;
pub const _NL_NUM_LC_IDENTIFICATION: C2RustUnnamed_13 = 786448;
pub const _NL_IDENTIFICATION_CODESET: C2RustUnnamed_13 = 786447;
pub const _NL_IDENTIFICATION_CATEGORY: C2RustUnnamed_13 = 786446;
pub const _NL_IDENTIFICATION_DATE: C2RustUnnamed_13 = 786445;
pub const _NL_IDENTIFICATION_REVISION: C2RustUnnamed_13 = 786444;
pub const _NL_IDENTIFICATION_ABBREVIATION: C2RustUnnamed_13 = 786443;
pub const _NL_IDENTIFICATION_APPLICATION: C2RustUnnamed_13 = 786442;
pub const _NL_IDENTIFICATION_AUDIENCE: C2RustUnnamed_13 = 786441;
pub const _NL_IDENTIFICATION_TERRITORY: C2RustUnnamed_13 = 786440;
pub const _NL_IDENTIFICATION_LANGUAGE: C2RustUnnamed_13 = 786439;
pub const _NL_IDENTIFICATION_FAX: C2RustUnnamed_13 = 786438;
pub const _NL_IDENTIFICATION_TEL: C2RustUnnamed_13 = 786437;
pub const _NL_IDENTIFICATION_EMAIL: C2RustUnnamed_13 = 786436;
pub const _NL_IDENTIFICATION_CONTACT: C2RustUnnamed_13 = 786435;
pub const _NL_IDENTIFICATION_ADDRESS: C2RustUnnamed_13 = 786434;
pub const _NL_IDENTIFICATION_SOURCE: C2RustUnnamed_13 = 786433;
pub const _NL_IDENTIFICATION_TITLE: C2RustUnnamed_13 = 786432;
pub const _NL_NUM_LC_MEASUREMENT: C2RustUnnamed_13 = 720898;
pub const _NL_MEASUREMENT_CODESET: C2RustUnnamed_13 = 720897;
pub const _NL_MEASUREMENT_MEASUREMENT: C2RustUnnamed_13 = 720896;
pub const _NL_NUM_LC_TELEPHONE: C2RustUnnamed_13 = 655365;
pub const _NL_TELEPHONE_CODESET: C2RustUnnamed_13 = 655364;
pub const _NL_TELEPHONE_INT_PREFIX: C2RustUnnamed_13 = 655363;
pub const _NL_TELEPHONE_INT_SELECT: C2RustUnnamed_13 = 655362;
pub const _NL_TELEPHONE_TEL_DOM_FMT: C2RustUnnamed_13 = 655361;
pub const _NL_TELEPHONE_TEL_INT_FMT: C2RustUnnamed_13 = 655360;
pub const _NL_NUM_LC_ADDRESS: C2RustUnnamed_13 = 589837;
pub const _NL_ADDRESS_CODESET: C2RustUnnamed_13 = 589836;
pub const _NL_ADDRESS_LANG_LIB: C2RustUnnamed_13 = 589835;
pub const _NL_ADDRESS_LANG_TERM: C2RustUnnamed_13 = 589834;
pub const _NL_ADDRESS_LANG_AB: C2RustUnnamed_13 = 589833;
pub const _NL_ADDRESS_LANG_NAME: C2RustUnnamed_13 = 589832;
pub const _NL_ADDRESS_COUNTRY_ISBN: C2RustUnnamed_13 = 589831;
pub const _NL_ADDRESS_COUNTRY_NUM: C2RustUnnamed_13 = 589830;
pub const _NL_ADDRESS_COUNTRY_CAR: C2RustUnnamed_13 = 589829;
pub const _NL_ADDRESS_COUNTRY_AB3: C2RustUnnamed_13 = 589828;
pub const _NL_ADDRESS_COUNTRY_AB2: C2RustUnnamed_13 = 589827;
pub const _NL_ADDRESS_COUNTRY_POST: C2RustUnnamed_13 = 589826;
pub const _NL_ADDRESS_COUNTRY_NAME: C2RustUnnamed_13 = 589825;
pub const _NL_ADDRESS_POSTAL_FMT: C2RustUnnamed_13 = 589824;
pub const _NL_NUM_LC_NAME: C2RustUnnamed_13 = 524295;
pub const _NL_NAME_CODESET: C2RustUnnamed_13 = 524294;
pub const _NL_NAME_NAME_MS: C2RustUnnamed_13 = 524293;
pub const _NL_NAME_NAME_MISS: C2RustUnnamed_13 = 524292;
pub const _NL_NAME_NAME_MRS: C2RustUnnamed_13 = 524291;
pub const _NL_NAME_NAME_MR: C2RustUnnamed_13 = 524290;
pub const _NL_NAME_NAME_GEN: C2RustUnnamed_13 = 524289;
pub const _NL_NAME_NAME_FMT: C2RustUnnamed_13 = 524288;
pub const _NL_NUM_LC_PAPER: C2RustUnnamed_13 = 458755;
pub const _NL_PAPER_CODESET: C2RustUnnamed_13 = 458754;
pub const _NL_PAPER_WIDTH: C2RustUnnamed_13 = 458753;
pub const _NL_PAPER_HEIGHT: C2RustUnnamed_13 = 458752;
pub const _NL_NUM_LC_MESSAGES: C2RustUnnamed_13 = 327685;
pub const _NL_MESSAGES_CODESET: C2RustUnnamed_13 = 327684;
pub const __NOSTR: C2RustUnnamed_13 = 327683;
pub const __YESSTR: C2RustUnnamed_13 = 327682;
pub const __NOEXPR: C2RustUnnamed_13 = 327681;
pub const __YESEXPR: C2RustUnnamed_13 = 327680;
pub const _NL_NUM_LC_NUMERIC: C2RustUnnamed_13 = 65542;
pub const _NL_NUMERIC_CODESET: C2RustUnnamed_13 = 65541;
pub const _NL_NUMERIC_THOUSANDS_SEP_WC: C2RustUnnamed_13 = 65540;
pub const _NL_NUMERIC_DECIMAL_POINT_WC: C2RustUnnamed_13 = 65539;
pub const __GROUPING: C2RustUnnamed_13 = 65538;
pub const THOUSEP: C2RustUnnamed_13 = 65537;
pub const __THOUSANDS_SEP: C2RustUnnamed_13 = 65537;
pub const RADIXCHAR: C2RustUnnamed_13 = 65536;
pub const __DECIMAL_POINT: C2RustUnnamed_13 = 65536;
pub const _NL_NUM_LC_MONETARY: C2RustUnnamed_13 = 262190;
pub const _NL_MONETARY_CODESET: C2RustUnnamed_13 = 262189;
pub const _NL_MONETARY_THOUSANDS_SEP_WC: C2RustUnnamed_13 = 262188;
pub const _NL_MONETARY_DECIMAL_POINT_WC: C2RustUnnamed_13 = 262187;
pub const _NL_MONETARY_CONVERSION_RATE: C2RustUnnamed_13 = 262186;
pub const _NL_MONETARY_DUO_VALID_TO: C2RustUnnamed_13 = 262185;
pub const _NL_MONETARY_DUO_VALID_FROM: C2RustUnnamed_13 = 262184;
pub const _NL_MONETARY_UNO_VALID_TO: C2RustUnnamed_13 = 262183;
pub const _NL_MONETARY_UNO_VALID_FROM: C2RustUnnamed_13 = 262182;
pub const _NL_MONETARY_DUO_INT_N_SIGN_POSN: C2RustUnnamed_13 = 262181;
pub const _NL_MONETARY_DUO_INT_P_SIGN_POSN: C2RustUnnamed_13 = 262180;
pub const _NL_MONETARY_DUO_N_SIGN_POSN: C2RustUnnamed_13 = 262179;
pub const _NL_MONETARY_DUO_P_SIGN_POSN: C2RustUnnamed_13 = 262178;
pub const _NL_MONETARY_DUO_INT_N_SEP_BY_SPACE: C2RustUnnamed_13 = 262177;
pub const _NL_MONETARY_DUO_INT_N_CS_PRECEDES: C2RustUnnamed_13 = 262176;
pub const _NL_MONETARY_DUO_INT_P_SEP_BY_SPACE: C2RustUnnamed_13 = 262175;
pub const _NL_MONETARY_DUO_INT_P_CS_PRECEDES: C2RustUnnamed_13 = 262174;
pub const _NL_MONETARY_DUO_N_SEP_BY_SPACE: C2RustUnnamed_13 = 262173;
pub const _NL_MONETARY_DUO_N_CS_PRECEDES: C2RustUnnamed_13 = 262172;
pub const _NL_MONETARY_DUO_P_SEP_BY_SPACE: C2RustUnnamed_13 = 262171;
pub const _NL_MONETARY_DUO_P_CS_PRECEDES: C2RustUnnamed_13 = 262170;
pub const _NL_MONETARY_DUO_FRAC_DIGITS: C2RustUnnamed_13 = 262169;
pub const _NL_MONETARY_DUO_INT_FRAC_DIGITS: C2RustUnnamed_13 = 262168;
pub const _NL_MONETARY_DUO_CURRENCY_SYMBOL: C2RustUnnamed_13 = 262167;
pub const _NL_MONETARY_DUO_INT_CURR_SYMBOL: C2RustUnnamed_13 = 262166;
pub const __INT_N_SIGN_POSN: C2RustUnnamed_13 = 262165;
pub const __INT_P_SIGN_POSN: C2RustUnnamed_13 = 262164;
pub const __INT_N_SEP_BY_SPACE: C2RustUnnamed_13 = 262163;
pub const __INT_N_CS_PRECEDES: C2RustUnnamed_13 = 262162;
pub const __INT_P_SEP_BY_SPACE: C2RustUnnamed_13 = 262161;
pub const __INT_P_CS_PRECEDES: C2RustUnnamed_13 = 262160;
pub const _NL_MONETARY_CRNCYSTR: C2RustUnnamed_13 = 262159;
pub const __N_SIGN_POSN: C2RustUnnamed_13 = 262158;
pub const __P_SIGN_POSN: C2RustUnnamed_13 = 262157;
pub const __N_SEP_BY_SPACE: C2RustUnnamed_13 = 262156;
pub const __N_CS_PRECEDES: C2RustUnnamed_13 = 262155;
pub const __P_SEP_BY_SPACE: C2RustUnnamed_13 = 262154;
pub const __P_CS_PRECEDES: C2RustUnnamed_13 = 262153;
pub const __FRAC_DIGITS: C2RustUnnamed_13 = 262152;
pub const __INT_FRAC_DIGITS: C2RustUnnamed_13 = 262151;
pub const __NEGATIVE_SIGN: C2RustUnnamed_13 = 262150;
pub const __POSITIVE_SIGN: C2RustUnnamed_13 = 262149;
pub const __MON_GROUPING: C2RustUnnamed_13 = 262148;
pub const __MON_THOUSANDS_SEP: C2RustUnnamed_13 = 262147;
pub const __MON_DECIMAL_POINT: C2RustUnnamed_13 = 262146;
pub const __CURRENCY_SYMBOL: C2RustUnnamed_13 = 262145;
pub const __INT_CURR_SYMBOL: C2RustUnnamed_13 = 262144;
pub const _NL_NUM_LC_CTYPE: C2RustUnnamed_13 = 86;
pub const _NL_CTYPE_EXTRA_MAP_14: C2RustUnnamed_13 = 85;
pub const _NL_CTYPE_EXTRA_MAP_13: C2RustUnnamed_13 = 84;
pub const _NL_CTYPE_EXTRA_MAP_12: C2RustUnnamed_13 = 83;
pub const _NL_CTYPE_EXTRA_MAP_11: C2RustUnnamed_13 = 82;
pub const _NL_CTYPE_EXTRA_MAP_10: C2RustUnnamed_13 = 81;
pub const _NL_CTYPE_EXTRA_MAP_9: C2RustUnnamed_13 = 80;
pub const _NL_CTYPE_EXTRA_MAP_8: C2RustUnnamed_13 = 79;
pub const _NL_CTYPE_EXTRA_MAP_7: C2RustUnnamed_13 = 78;
pub const _NL_CTYPE_EXTRA_MAP_6: C2RustUnnamed_13 = 77;
pub const _NL_CTYPE_EXTRA_MAP_5: C2RustUnnamed_13 = 76;
pub const _NL_CTYPE_EXTRA_MAP_4: C2RustUnnamed_13 = 75;
pub const _NL_CTYPE_EXTRA_MAP_3: C2RustUnnamed_13 = 74;
pub const _NL_CTYPE_EXTRA_MAP_2: C2RustUnnamed_13 = 73;
pub const _NL_CTYPE_EXTRA_MAP_1: C2RustUnnamed_13 = 72;
pub const _NL_CTYPE_NONASCII_CASE: C2RustUnnamed_13 = 71;
pub const _NL_CTYPE_MAP_TO_NONASCII: C2RustUnnamed_13 = 70;
pub const _NL_CTYPE_TRANSLIT_IGNORE: C2RustUnnamed_13 = 69;
pub const _NL_CTYPE_TRANSLIT_IGNORE_LEN: C2RustUnnamed_13 = 68;
pub const _NL_CTYPE_TRANSLIT_DEFAULT_MISSING: C2RustUnnamed_13 = 67;
pub const _NL_CTYPE_TRANSLIT_DEFAULT_MISSING_LEN: C2RustUnnamed_13 = 66;
pub const _NL_CTYPE_TRANSLIT_TO_TBL: C2RustUnnamed_13 = 65;
pub const _NL_CTYPE_TRANSLIT_TO_IDX: C2RustUnnamed_13 = 64;
pub const _NL_CTYPE_TRANSLIT_FROM_TBL: C2RustUnnamed_13 = 63;
pub const _NL_CTYPE_TRANSLIT_FROM_IDX: C2RustUnnamed_13 = 62;
pub const _NL_CTYPE_TRANSLIT_TAB_SIZE: C2RustUnnamed_13 = 61;
pub const _NL_CTYPE_OUTDIGIT9_WC: C2RustUnnamed_13 = 60;
pub const _NL_CTYPE_OUTDIGIT8_WC: C2RustUnnamed_13 = 59;
pub const _NL_CTYPE_OUTDIGIT7_WC: C2RustUnnamed_13 = 58;
pub const _NL_CTYPE_OUTDIGIT6_WC: C2RustUnnamed_13 = 57;
pub const _NL_CTYPE_OUTDIGIT5_WC: C2RustUnnamed_13 = 56;
pub const _NL_CTYPE_OUTDIGIT4_WC: C2RustUnnamed_13 = 55;
pub const _NL_CTYPE_OUTDIGIT3_WC: C2RustUnnamed_13 = 54;
pub const _NL_CTYPE_OUTDIGIT2_WC: C2RustUnnamed_13 = 53;
pub const _NL_CTYPE_OUTDIGIT1_WC: C2RustUnnamed_13 = 52;
pub const _NL_CTYPE_OUTDIGIT0_WC: C2RustUnnamed_13 = 51;
pub const _NL_CTYPE_OUTDIGIT9_MB: C2RustUnnamed_13 = 50;
pub const _NL_CTYPE_OUTDIGIT8_MB: C2RustUnnamed_13 = 49;
pub const _NL_CTYPE_OUTDIGIT7_MB: C2RustUnnamed_13 = 48;
pub const _NL_CTYPE_OUTDIGIT6_MB: C2RustUnnamed_13 = 47;
pub const _NL_CTYPE_OUTDIGIT5_MB: C2RustUnnamed_13 = 46;
pub const _NL_CTYPE_OUTDIGIT4_MB: C2RustUnnamed_13 = 45;
pub const _NL_CTYPE_OUTDIGIT3_MB: C2RustUnnamed_13 = 44;
pub const _NL_CTYPE_OUTDIGIT2_MB: C2RustUnnamed_13 = 43;
pub const _NL_CTYPE_OUTDIGIT1_MB: C2RustUnnamed_13 = 42;
pub const _NL_CTYPE_OUTDIGIT0_MB: C2RustUnnamed_13 = 41;
pub const _NL_CTYPE_INDIGITS9_WC: C2RustUnnamed_13 = 40;
pub const _NL_CTYPE_INDIGITS8_WC: C2RustUnnamed_13 = 39;
pub const _NL_CTYPE_INDIGITS7_WC: C2RustUnnamed_13 = 38;
pub const _NL_CTYPE_INDIGITS6_WC: C2RustUnnamed_13 = 37;
pub const _NL_CTYPE_INDIGITS5_WC: C2RustUnnamed_13 = 36;
pub const _NL_CTYPE_INDIGITS4_WC: C2RustUnnamed_13 = 35;
pub const _NL_CTYPE_INDIGITS3_WC: C2RustUnnamed_13 = 34;
pub const _NL_CTYPE_INDIGITS2_WC: C2RustUnnamed_13 = 33;
pub const _NL_CTYPE_INDIGITS1_WC: C2RustUnnamed_13 = 32;
pub const _NL_CTYPE_INDIGITS0_WC: C2RustUnnamed_13 = 31;
pub const _NL_CTYPE_INDIGITS_WC_LEN: C2RustUnnamed_13 = 30;
pub const _NL_CTYPE_INDIGITS9_MB: C2RustUnnamed_13 = 29;
pub const _NL_CTYPE_INDIGITS8_MB: C2RustUnnamed_13 = 28;
pub const _NL_CTYPE_INDIGITS7_MB: C2RustUnnamed_13 = 27;
pub const _NL_CTYPE_INDIGITS6_MB: C2RustUnnamed_13 = 26;
pub const _NL_CTYPE_INDIGITS5_MB: C2RustUnnamed_13 = 25;
pub const _NL_CTYPE_INDIGITS4_MB: C2RustUnnamed_13 = 24;
pub const _NL_CTYPE_INDIGITS3_MB: C2RustUnnamed_13 = 23;
pub const _NL_CTYPE_INDIGITS2_MB: C2RustUnnamed_13 = 22;
pub const _NL_CTYPE_INDIGITS1_MB: C2RustUnnamed_13 = 21;
pub const _NL_CTYPE_INDIGITS0_MB: C2RustUnnamed_13 = 20;
pub const _NL_CTYPE_INDIGITS_MB_LEN: C2RustUnnamed_13 = 19;
pub const _NL_CTYPE_MAP_OFFSET: C2RustUnnamed_13 = 18;
pub const _NL_CTYPE_CLASS_OFFSET: C2RustUnnamed_13 = 17;
pub const _NL_CTYPE_TOLOWER32: C2RustUnnamed_13 = 16;
pub const _NL_CTYPE_TOUPPER32: C2RustUnnamed_13 = 15;
pub const CODESET: C2RustUnnamed_13 = 14;
pub const _NL_CTYPE_CODESET_NAME: C2RustUnnamed_13 = 14;
pub const _NL_CTYPE_MB_CUR_MAX: C2RustUnnamed_13 = 13;
pub const _NL_CTYPE_WIDTH: C2RustUnnamed_13 = 12;
pub const _NL_CTYPE_MAP_NAMES: C2RustUnnamed_13 = 11;
pub const _NL_CTYPE_CLASS_NAMES: C2RustUnnamed_13 = 10;
pub const _NL_CTYPE_GAP6: C2RustUnnamed_13 = 9;
pub const _NL_CTYPE_GAP5: C2RustUnnamed_13 = 8;
pub const _NL_CTYPE_GAP4: C2RustUnnamed_13 = 7;
pub const _NL_CTYPE_GAP3: C2RustUnnamed_13 = 6;
pub const _NL_CTYPE_CLASS32: C2RustUnnamed_13 = 5;
pub const _NL_CTYPE_GAP2: C2RustUnnamed_13 = 4;
pub const _NL_CTYPE_TOLOWER: C2RustUnnamed_13 = 3;
pub const _NL_CTYPE_GAP1: C2RustUnnamed_13 = 2;
pub const _NL_CTYPE_TOUPPER: C2RustUnnamed_13 = 1;
pub const _NL_CTYPE_CLASS: C2RustUnnamed_13 = 0;
pub const _NL_NUM_LC_COLLATE: C2RustUnnamed_13 = 196627;
pub const _NL_COLLATE_CODESET: C2RustUnnamed_13 = 196626;
pub const _NL_COLLATE_COLLSEQWC: C2RustUnnamed_13 = 196625;
pub const _NL_COLLATE_COLLSEQMB: C2RustUnnamed_13 = 196624;
pub const _NL_COLLATE_SYMB_EXTRAMB: C2RustUnnamed_13 = 196623;
pub const _NL_COLLATE_SYMB_TABLEMB: C2RustUnnamed_13 = 196622;
pub const _NL_COLLATE_SYMB_HASH_SIZEMB: C2RustUnnamed_13 = 196621;
pub const _NL_COLLATE_INDIRECTWC: C2RustUnnamed_13 = 196620;
pub const _NL_COLLATE_EXTRAWC: C2RustUnnamed_13 = 196619;
pub const _NL_COLLATE_WEIGHTWC: C2RustUnnamed_13 = 196618;
pub const _NL_COLLATE_TABLEWC: C2RustUnnamed_13 = 196617;
pub const _NL_COLLATE_GAP3: C2RustUnnamed_13 = 196616;
pub const _NL_COLLATE_GAP2: C2RustUnnamed_13 = 196615;
pub const _NL_COLLATE_GAP1: C2RustUnnamed_13 = 196614;
pub const _NL_COLLATE_INDIRECTMB: C2RustUnnamed_13 = 196613;
pub const _NL_COLLATE_EXTRAMB: C2RustUnnamed_13 = 196612;
pub const _NL_COLLATE_WEIGHTMB: C2RustUnnamed_13 = 196611;
pub const _NL_COLLATE_TABLEMB: C2RustUnnamed_13 = 196610;
pub const _NL_COLLATE_RULESETS: C2RustUnnamed_13 = 196609;
pub const _NL_COLLATE_NRULES: C2RustUnnamed_13 = 196608;
pub const _NL_NUM_LC_TIME: C2RustUnnamed_13 = 131231;
pub const _NL_WABALTMON_12: C2RustUnnamed_13 = 131230;
pub const _NL_WABALTMON_11: C2RustUnnamed_13 = 131229;
pub const _NL_WABALTMON_10: C2RustUnnamed_13 = 131228;
pub const _NL_WABALTMON_9: C2RustUnnamed_13 = 131227;
pub const _NL_WABALTMON_8: C2RustUnnamed_13 = 131226;
pub const _NL_WABALTMON_7: C2RustUnnamed_13 = 131225;
pub const _NL_WABALTMON_6: C2RustUnnamed_13 = 131224;
pub const _NL_WABALTMON_5: C2RustUnnamed_13 = 131223;
pub const _NL_WABALTMON_4: C2RustUnnamed_13 = 131222;
pub const _NL_WABALTMON_3: C2RustUnnamed_13 = 131221;
pub const _NL_WABALTMON_2: C2RustUnnamed_13 = 131220;
pub const _NL_WABALTMON_1: C2RustUnnamed_13 = 131219;
pub const _NL_ABALTMON_12: C2RustUnnamed_13 = 131218;
pub const _NL_ABALTMON_11: C2RustUnnamed_13 = 131217;
pub const _NL_ABALTMON_10: C2RustUnnamed_13 = 131216;
pub const _NL_ABALTMON_9: C2RustUnnamed_13 = 131215;
pub const _NL_ABALTMON_8: C2RustUnnamed_13 = 131214;
pub const _NL_ABALTMON_7: C2RustUnnamed_13 = 131213;
pub const _NL_ABALTMON_6: C2RustUnnamed_13 = 131212;
pub const _NL_ABALTMON_5: C2RustUnnamed_13 = 131211;
pub const _NL_ABALTMON_4: C2RustUnnamed_13 = 131210;
pub const _NL_ABALTMON_3: C2RustUnnamed_13 = 131209;
pub const _NL_ABALTMON_2: C2RustUnnamed_13 = 131208;
pub const _NL_ABALTMON_1: C2RustUnnamed_13 = 131207;
pub const _NL_WALTMON_12: C2RustUnnamed_13 = 131206;
pub const _NL_WALTMON_11: C2RustUnnamed_13 = 131205;
pub const _NL_WALTMON_10: C2RustUnnamed_13 = 131204;
pub const _NL_WALTMON_9: C2RustUnnamed_13 = 131203;
pub const _NL_WALTMON_8: C2RustUnnamed_13 = 131202;
pub const _NL_WALTMON_7: C2RustUnnamed_13 = 131201;
pub const _NL_WALTMON_6: C2RustUnnamed_13 = 131200;
pub const _NL_WALTMON_5: C2RustUnnamed_13 = 131199;
pub const _NL_WALTMON_4: C2RustUnnamed_13 = 131198;
pub const _NL_WALTMON_3: C2RustUnnamed_13 = 131197;
pub const _NL_WALTMON_2: C2RustUnnamed_13 = 131196;
pub const _NL_WALTMON_1: C2RustUnnamed_13 = 131195;
pub const __ALTMON_12: C2RustUnnamed_13 = 131194;
pub const __ALTMON_11: C2RustUnnamed_13 = 131193;
pub const __ALTMON_10: C2RustUnnamed_13 = 131192;
pub const __ALTMON_9: C2RustUnnamed_13 = 131191;
pub const __ALTMON_8: C2RustUnnamed_13 = 131190;
pub const __ALTMON_7: C2RustUnnamed_13 = 131189;
pub const __ALTMON_6: C2RustUnnamed_13 = 131188;
pub const __ALTMON_5: C2RustUnnamed_13 = 131187;
pub const __ALTMON_4: C2RustUnnamed_13 = 131186;
pub const __ALTMON_3: C2RustUnnamed_13 = 131185;
pub const __ALTMON_2: C2RustUnnamed_13 = 131184;
pub const __ALTMON_1: C2RustUnnamed_13 = 131183;
pub const _NL_TIME_CODESET: C2RustUnnamed_13 = 131182;
pub const _NL_W_DATE_FMT: C2RustUnnamed_13 = 131181;
pub const _DATE_FMT: C2RustUnnamed_13 = 131180;
pub const _NL_TIME_TIMEZONE: C2RustUnnamed_13 = 131179;
pub const _NL_TIME_CAL_DIRECTION: C2RustUnnamed_13 = 131178;
pub const _NL_TIME_FIRST_WORKDAY: C2RustUnnamed_13 = 131177;
pub const _NL_TIME_FIRST_WEEKDAY: C2RustUnnamed_13 = 131176;
pub const _NL_TIME_WEEK_1STWEEK: C2RustUnnamed_13 = 131175;
pub const _NL_TIME_WEEK_1STDAY: C2RustUnnamed_13 = 131174;
pub const _NL_TIME_WEEK_NDAYS: C2RustUnnamed_13 = 131173;
pub const _NL_WERA_T_FMT: C2RustUnnamed_13 = 131172;
pub const _NL_WERA_D_T_FMT: C2RustUnnamed_13 = 131171;
pub const _NL_WALT_DIGITS: C2RustUnnamed_13 = 131170;
pub const _NL_WERA_D_FMT: C2RustUnnamed_13 = 131169;
pub const _NL_WERA_YEAR: C2RustUnnamed_13 = 131168;
pub const _NL_WT_FMT_AMPM: C2RustUnnamed_13 = 131167;
pub const _NL_WT_FMT: C2RustUnnamed_13 = 131166;
pub const _NL_WD_FMT: C2RustUnnamed_13 = 131165;
pub const _NL_WD_T_FMT: C2RustUnnamed_13 = 131164;
pub const _NL_WPM_STR: C2RustUnnamed_13 = 131163;
pub const _NL_WAM_STR: C2RustUnnamed_13 = 131162;
pub const _NL_WMON_12: C2RustUnnamed_13 = 131161;
pub const _NL_WMON_11: C2RustUnnamed_13 = 131160;
pub const _NL_WMON_10: C2RustUnnamed_13 = 131159;
pub const _NL_WMON_9: C2RustUnnamed_13 = 131158;
pub const _NL_WMON_8: C2RustUnnamed_13 = 131157;
pub const _NL_WMON_7: C2RustUnnamed_13 = 131156;
pub const _NL_WMON_6: C2RustUnnamed_13 = 131155;
pub const _NL_WMON_5: C2RustUnnamed_13 = 131154;
pub const _NL_WMON_4: C2RustUnnamed_13 = 131153;
pub const _NL_WMON_3: C2RustUnnamed_13 = 131152;
pub const _NL_WMON_2: C2RustUnnamed_13 = 131151;
pub const _NL_WMON_1: C2RustUnnamed_13 = 131150;
pub const _NL_WABMON_12: C2RustUnnamed_13 = 131149;
pub const _NL_WABMON_11: C2RustUnnamed_13 = 131148;
pub const _NL_WABMON_10: C2RustUnnamed_13 = 131147;
pub const _NL_WABMON_9: C2RustUnnamed_13 = 131146;
pub const _NL_WABMON_8: C2RustUnnamed_13 = 131145;
pub const _NL_WABMON_7: C2RustUnnamed_13 = 131144;
pub const _NL_WABMON_6: C2RustUnnamed_13 = 131143;
pub const _NL_WABMON_5: C2RustUnnamed_13 = 131142;
pub const _NL_WABMON_4: C2RustUnnamed_13 = 131141;
pub const _NL_WABMON_3: C2RustUnnamed_13 = 131140;
pub const _NL_WABMON_2: C2RustUnnamed_13 = 131139;
pub const _NL_WABMON_1: C2RustUnnamed_13 = 131138;
pub const _NL_WDAY_7: C2RustUnnamed_13 = 131137;
pub const _NL_WDAY_6: C2RustUnnamed_13 = 131136;
pub const _NL_WDAY_5: C2RustUnnamed_13 = 131135;
pub const _NL_WDAY_4: C2RustUnnamed_13 = 131134;
pub const _NL_WDAY_3: C2RustUnnamed_13 = 131133;
pub const _NL_WDAY_2: C2RustUnnamed_13 = 131132;
pub const _NL_WDAY_1: C2RustUnnamed_13 = 131131;
pub const _NL_WABDAY_7: C2RustUnnamed_13 = 131130;
pub const _NL_WABDAY_6: C2RustUnnamed_13 = 131129;
pub const _NL_WABDAY_5: C2RustUnnamed_13 = 131128;
pub const _NL_WABDAY_4: C2RustUnnamed_13 = 131127;
pub const _NL_WABDAY_3: C2RustUnnamed_13 = 131126;
pub const _NL_WABDAY_2: C2RustUnnamed_13 = 131125;
pub const _NL_WABDAY_1: C2RustUnnamed_13 = 131124;
pub const _NL_TIME_ERA_ENTRIES: C2RustUnnamed_13 = 131123;
pub const _NL_TIME_ERA_NUM_ENTRIES: C2RustUnnamed_13 = 131122;
pub const ERA_T_FMT: C2RustUnnamed_13 = 131121;
pub const ERA_D_T_FMT: C2RustUnnamed_13 = 131120;
pub const ALT_DIGITS: C2RustUnnamed_13 = 131119;
pub const ERA_D_FMT: C2RustUnnamed_13 = 131118;
pub const __ERA_YEAR: C2RustUnnamed_13 = 131117;
pub const ERA: C2RustUnnamed_13 = 131116;
pub const T_FMT_AMPM: C2RustUnnamed_13 = 131115;
pub const T_FMT: C2RustUnnamed_13 = 131114;
pub const D_FMT: C2RustUnnamed_13 = 131113;
pub const D_T_FMT: C2RustUnnamed_13 = 131112;
pub const PM_STR: C2RustUnnamed_13 = 131111;
pub const AM_STR: C2RustUnnamed_13 = 131110;
pub const MON_12: C2RustUnnamed_13 = 131109;
pub const MON_11: C2RustUnnamed_13 = 131108;
pub const MON_10: C2RustUnnamed_13 = 131107;
pub const MON_9: C2RustUnnamed_13 = 131106;
pub const MON_8: C2RustUnnamed_13 = 131105;
pub const MON_7: C2RustUnnamed_13 = 131104;
pub const MON_6: C2RustUnnamed_13 = 131103;
pub const MON_5: C2RustUnnamed_13 = 131102;
pub const MON_4: C2RustUnnamed_13 = 131101;
pub const MON_3: C2RustUnnamed_13 = 131100;
pub const MON_2: C2RustUnnamed_13 = 131099;
pub const MON_1: C2RustUnnamed_13 = 131098;
pub const ABMON_12: C2RustUnnamed_13 = 131097;
pub const ABMON_11: C2RustUnnamed_13 = 131096;
pub const ABMON_10: C2RustUnnamed_13 = 131095;
pub const ABMON_9: C2RustUnnamed_13 = 131094;
pub const ABMON_8: C2RustUnnamed_13 = 131093;
pub const ABMON_7: C2RustUnnamed_13 = 131092;
pub const ABMON_6: C2RustUnnamed_13 = 131091;
pub const ABMON_5: C2RustUnnamed_13 = 131090;
pub const ABMON_4: C2RustUnnamed_13 = 131089;
pub const ABMON_3: C2RustUnnamed_13 = 131088;
pub const ABMON_2: C2RustUnnamed_13 = 131087;
pub const ABMON_1: C2RustUnnamed_13 = 131086;
pub const DAY_7: C2RustUnnamed_13 = 131085;
pub const DAY_6: C2RustUnnamed_13 = 131084;
pub const DAY_5: C2RustUnnamed_13 = 131083;
pub const DAY_4: C2RustUnnamed_13 = 131082;
pub const DAY_3: C2RustUnnamed_13 = 131081;
pub const DAY_2: C2RustUnnamed_13 = 131080;
pub const DAY_1: C2RustUnnamed_13 = 131079;
pub const ABDAY_7: C2RustUnnamed_13 = 131078;
pub const ABDAY_6: C2RustUnnamed_13 = 131077;
pub const ABDAY_5: C2RustUnnamed_13 = 131076;
pub const ABDAY_4: C2RustUnnamed_13 = 131075;
pub const ABDAY_3: C2RustUnnamed_13 = 131074;
pub const ABDAY_2: C2RustUnnamed_13 = 131073;
pub const ABDAY_1: C2RustUnnamed_13 = 131072;
pub const PointerRoot: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
pub const CurrentTime: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const BadAccess: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const NorthWestGravity: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NorthEastGravity: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const CenterGravity: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const XA_STRING: Atom = 31 as ::core::ffi::c_int as Atom;
pub const True: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ENOENT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const X_ChangeWindowAttributes: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const WNOHANG: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SIGINT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SIGTERM: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const SIGHUP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SIGALRM: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const EXIT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EXIT_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PACKAGE: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"ratpoison\0") };
pub const PACKAGE_BUGREPORT: [::core::ffi::c_char; 27] = unsafe {
    ::core::mem::transmute::<[u8; 27], [::core::ffi::c_char; 27]>(*b"ratpoison-devel@nongnu.org\0")
};
pub const VERSION: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"1.4.9\0") };
pub const SIGCHLD: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const no_argument: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const required_argument: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WAIT_ANY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const __LC_CTYPE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const F_GETFD: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_SETFD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const FD_CLOEXEC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ROOT_KEYMAP: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"root\0") };
pub const TOP_KEYMAP: [::core::ffi::c_char; 4] =
    unsafe { ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"top\0") };
pub const DEFAULT_XFT_FONT: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"Mono-11\0") };
pub const MAX_LEGACY_SNPRINTF_SIZE: ::core::ffi::c_int = 102400 as ::core::ffi::c_int;
pub const LC_CTYPE: ::core::ffi::c_int = __LC_CTYPE;
pub const MESSAGE_WELCOME: [::core::ffi::c_char; 44] = unsafe {
    ::core::mem::transmute::<[u8; 44], [::core::ffi::c_char; 44]>(
        *b"Welcome to ratpoison! Hit `%s %s' for help.\0",
    )
};
pub const STYLE_COLUMN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WIN_NAME_TITLE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut ratpoison_longopts: [option; 7] = [
    option {
        name: b"help\0" as *const u8 as *const ::core::ffi::c_char,
        has_arg: no_argument,
        flag: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        val: 'h' as i32,
    },
    option {
        name: b"interactive\0" as *const u8 as *const ::core::ffi::c_char,
        has_arg: no_argument,
        flag: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        val: 'i' as i32,
    },
    option {
        name: b"version\0" as *const u8 as *const ::core::ffi::c_char,
        has_arg: no_argument,
        flag: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        val: 'v' as i32,
    },
    option {
        name: b"command\0" as *const u8 as *const ::core::ffi::c_char,
        has_arg: required_argument,
        flag: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        val: 'c' as i32,
    },
    option {
        name: b"display\0" as *const u8 as *const ::core::ffi::c_char,
        has_arg: required_argument,
        flag: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        val: 'd' as i32,
    },
    option {
        name: b"file\0" as *const u8 as *const ::core::ffi::c_char,
        has_arg: required_argument,
        flag: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        val: 'f' as i32,
    },
    option {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        has_arg: 0 as ::core::ffi::c_int,
        flag: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        val: 0 as ::core::ffi::c_int,
    },
];
static mut ratpoison_opts: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"hvic:d:s:f:\0") };
#[no_mangle]
pub unsafe extern "C" fn fatal(mut msg: *const ::core::ffi::c_char) {
    fprintf(
        stderr,
        b"ratpoison: %s\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
    );
    abort();
}
#[no_mangle]
pub unsafe extern "C" fn xmalloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut value: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    value = malloc(size);
    if value.is_null() {
        fatal(b"Virtual memory exhausted\0" as *const u8 as *const ::core::ffi::c_char);
    }
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn xrealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut value: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    value = realloc(ptr, size);
    if value.is_null() {
        fatal(b"Virtual memory exhausted\0" as *const u8 as *const ::core::ffi::c_char);
    }
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn xstrdup(mut s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    value = strdup(s);
    if value.is_null() {
        fatal(b"Virtual memory exhausted\0" as *const u8 as *const ::core::ffi::c_char);
    }
    return value;
}
#[no_mangle]
pub unsafe extern "C" fn xvsprintf(
    mut fmt: *mut ::core::ffi::c_char,
    mut ap: ::core::ffi::VaList,
) -> *mut ::core::ffi::c_char {
    let mut size: ::core::ffi::c_int = 0;
    let mut nchars: ::core::ffi::c_int = 0;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ap_copy: ::core::ffi::VaListImpl;
    size = strlen(fmt).wrapping_add(1 as size_t) as ::core::ffi::c_int;
    buffer = xmalloc(size as size_t) as *mut ::core::ffi::c_char;
    loop {
        ap_copy = ap.clone();
        nchars = vsnprintf(buffer, size as size_t, fmt, ap_copy.as_va_list());
        if nchars > -(1 as ::core::ffi::c_int) && nchars < size {
            return buffer;
        } else {
            if nchars > -(1 as ::core::ffi::c_int) {
                size = nchars + 1 as ::core::ffi::c_int;
            } else if size < MAX_LEGACY_SNPRINTF_SIZE {
                size *= 2 as ::core::ffi::c_int;
            } else {
                free(buffer as *mut ::core::ffi::c_void);
                break;
            }
            buffer = xrealloc(buffer as *mut ::core::ffi::c_void, size as size_t)
                as *mut ::core::ffi::c_char;
        }
    }
    return xstrdup(b"<FAILURE>\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn xsprintf(
    mut fmt: *mut ::core::ffi::c_char,
    mut args: ...
) -> *mut ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    buffer = xvsprintf(fmt, ap.as_va_list());
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn strtok_ws(mut s: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut nonws: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    static mut last: *mut ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
    if !s.is_null() {
        last = s;
    } else if last.is_null() {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
            185 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"strtok_ws() called but not initalized, this is a *BUG*\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        fflush(stdout);
        abort();
    }
    while *last as ::core::ffi::c_int != 0
        && *(*__ctype_b_loc()).offset(*last as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        last = last.offset(1);
    }
    if *last as ::core::ffi::c_int == '\0' as i32 {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    nonws = last;
    while *last as ::core::ffi::c_int != 0
        && *(*__ctype_b_loc()).offset(*last as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        last = last.offset(1);
    }
    if *last != 0 {
        *last = '\0' as i32 as ::core::ffi::c_char;
        last = last.offset(1);
    }
    return nonws;
}
#[no_mangle]
pub unsafe extern "C" fn str_comp(
    mut s1: *mut ::core::ffi::c_char,
    mut s2: *mut ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < len {
        if ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int =
                        *s1.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int;
                    __res =
                        (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                } else {
                    __res = toupper(
                        *s1.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(*s1.offset(i as isize)
                    as ::core::ffi::c_uchar
                    as ::core::ffi::c_int
                    as isize) as ::core::ffi::c_int;
            }
            __res
        }) != ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int =
                        *s2.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int;
                    __res =
                        (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                } else {
                    __res = toupper(
                        *s2.offset(i as isize) as ::core::ffi::c_uchar as ::core::ffi::c_int
                    );
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(*s2.offset(i as isize)
                    as ::core::ffi::c_uchar
                    as ::core::ffi::c_int
                    as isize) as ::core::ffi::c_int;
            }
            __res
        }) {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn sighandler(mut signum: ::core::ffi::c_int) {
    kill_signalled += 1;
}
unsafe extern "C" fn hup_handler(mut signum: ::core::ffi::c_int) {
    hup_signalled += 1;
}
unsafe extern "C" fn alrm_handler(mut signum: ::core::ffi::c_int) {
    alarm_signalled += 1;
}
#[no_mangle]
pub unsafe extern "C" fn check_child_procs() {
    let mut cur: *mut rp_child_info = ::core::ptr::null_mut::<rp_child_info>();
    let mut pid: ::core::ffi::c_int = 0;
    let mut status: ::core::ffi::c_int = 0;
    loop {
        pid = waitpid(WAIT_ANY, &raw mut status, WNOHANG) as ::core::ffi::c_int;
        if pid <= 0 as ::core::ffi::c_int {
            break;
        }
        cur = ({
            let mut __mptr: *const list_head = rp_children.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_child_info
        }) as *mut rp_child_info;
        while &raw mut (*cur).node != &raw mut rp_children {
            if (*cur).pid == pid {
                (*cur).terminated = 1 as ::core::ffi::c_int;
                (*cur).status = (status & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int;
                break;
            } else {
                cur = ({
                    let mut __mptr: *const list_head = (*cur).node.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(56 as ::core::ffi::c_ulong as isize))
                        as *mut rp_child_info
                }) as *mut rp_child_info;
            }
        }
        chld_signalled = 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn chld_handler(mut signum: ::core::ffi::c_int) {
    let mut serrno: ::core::ffi::c_int = 0;
    serrno = *__errno_location();
    check_child_procs();
    *__errno_location() = serrno;
}
unsafe extern "C" fn handler(mut d: *mut Display, mut e: *mut XErrorEvent) -> ::core::ffi::c_int {
    let mut error_msg: [::core::ffi::c_char; 100] = [0; 100];
    if (*e).request_code as ::core::ffi::c_int == X_ChangeWindowAttributes
        && (*e).error_code as ::core::ffi::c_int == BadAccess
    {
        fprintf(
            stderr,
            b"ratpoison: There can be only ONE.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exit(EXIT_FAILURE);
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn set_sig_handler(
    mut sig: ::core::ffi::c_int,
    mut action: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
) {
    let mut act: sigaction = sigaction {
        __sigaction_handler: C2RustUnnamed_11 { sa_handler: None },
        sa_mask: __sigset_t { __val: [0; 16] },
        sa_flags: 0,
        sa_restorer: None,
    };
    memset(
        &raw mut act as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sigaction>() as size_t,
    );
    act.__sigaction_handler.sa_handler = action as __sighandler_t;
    sigemptyset(&raw mut act.sa_mask);
    if sigaction(sig, &raw mut act, ::core::ptr::null_mut::<sigaction>()) != 0 {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
            320 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Error setting signal handler: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
        fflush(stdout);
    }
}
unsafe extern "C" fn print_version() {
    printf(
        b"%s %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        PACKAGE.as_ptr(),
        VERSION.as_ptr(),
    );
    printf(b"Copyright (C) 2000-2008 Shawn Betts\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    exit(EXIT_SUCCESS);
}
unsafe extern "C" fn print_help() {
    printf(
        b"Help for %s %s\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        PACKAGE.as_ptr(),
        VERSION.as_ptr(),
    );
    printf(
        b"-h, --help            Display this help screen\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"-v, --version         Display the version\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(
        b"-d, --display <dpy>   Set the X display to use\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"-c, --command <cmd>   Send ratpoison a colon-command\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"-i, --interactive     Execute commands in interactive mode\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"-f, --file <file>     Specify an alternative configuration file\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"Report bugs to %s\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        PACKAGE_BUGREPORT.as_ptr(),
    );
    exit(EXIT_SUCCESS);
}
#[no_mangle]
pub unsafe extern "C" fn set_close_on_exec(mut fd: ::core::ffi::c_int) {
    let mut flags: ::core::ffi::c_int = fcntl(fd, F_GETFD);
    if flags >= 0 as ::core::ffi::c_int {
        fcntl(fd, F_SETFD, flags | FD_CLOEXEC);
    }
}
#[no_mangle]
pub unsafe extern "C" fn read_rc_file(mut file: *mut FILE) {
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut linesize: size_t = 256 as size_t;
    line = xmalloc(linesize) as *mut ::core::ffi::c_char;
    while getline(&raw mut line, &raw mut linesize, file) != -(1 as ::core::ffi::c_int) as __ssize_t
    {
        *line.offset(strcspn(line, b"\n\0" as *const u8 as *const ::core::ffi::c_char) as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        if *line as ::core::ffi::c_int != '\0' as i32 && *line as ::core::ffi::c_int != '#' as i32 {
            let mut result: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
            result = command(0 as ::core::ffi::c_int, line);
            if !result.is_null() {
                cmdret_free(result);
            }
        }
    }
    free(line as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn get_homedir() -> *const ::core::ffi::c_char {
    let mut homedir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    homedir = getenv(b"HOME\0" as *const u8 as *const ::core::ffi::c_char);
    if !homedir.is_null()
        && *homedir.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
    {
        homedir = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if homedir.is_null() {
        let mut pw: *mut passwd = ::core::ptr::null_mut::<passwd>();
        pw = getpwuid(getuid());
        if !pw.is_null() {
            homedir = (*pw).pw_dir;
        }
        if !homedir.is_null()
            && *homedir.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '\0' as i32
        {
            homedir = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    return homedir;
}
unsafe extern "C" fn read_startup_files(
    mut alt_rcfile: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fileptr: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if !alt_rcfile.is_null() {
        fileptr = fopen(
            alt_rcfile,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if fileptr.is_null() {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
                426 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"ratpoison: could not open %s (%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
                alt_rcfile,
                strerror(*__errno_location()),
            );
            fflush(stdout);
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        let mut homedir: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        homedir = get_homedir();
        if homedir.is_null() {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
                438 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"ratpoison: no home directory!?\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(stdout);
        } else {
            filename = xsprintf(
                b"%s/.ratpoisonrc\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                homedir,
            );
            fileptr =
                fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if fileptr.is_null() && *__errno_location() != ENOENT {
                printf(
                    b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                    b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
                    445 as ::core::ffi::c_int,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                );
                printf(
                    b"ratpoison: could not open %s (%s)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    filename,
                    strerror(*__errno_location()),
                );
                fflush(stdout);
            }
            free(filename as *mut ::core::ffi::c_void);
        }
        if fileptr.is_null() {
            filename = xsprintf(
                b"%s/ratpoisonrc\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                SYSCONFDIR.as_ptr(),
            );
            fileptr =
                fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if fileptr.is_null() && *__errno_location() != ENOENT {
                printf(
                    b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                    b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
                    457 as ::core::ffi::c_int,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                );
                printf(
                    b"ratpoison: could not open %s (%s)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    filename,
                    strerror(*__errno_location()),
                );
                fflush(stdout);
            }
            free(filename as *mut ::core::ffi::c_void);
        }
    }
    if !fileptr.is_null() {
        set_close_on_exec(fileno(fileptr));
        read_rc_file(fileptr);
        fclose(fileptr);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn show_welcome_message() {
    let mut help_action: *mut rp_action = ::core::ptr::null_mut::<rp_action>();
    let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut help: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    prefix = keysym_to_string(prefix_key.sym, prefix_key.state);
    map = find_keymap(ROOT_KEYMAP.as_ptr() as *mut ::core::ffi::c_char);
    help_action = find_keybinding_by_action(
        b"help root\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    if !help_action.is_null() {
        help = keysym_to_string((*help_action).key, (*help_action).state);
    } else {
        help = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if !help.is_null() {
        if strcmp(
            help,
            b"question\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            marked_message_printf(
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                MESSAGE_WELCOME.as_ptr() as *mut ::core::ffi::c_char,
                prefix,
                b"?\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            marked_message_printf(
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                MESSAGE_WELCOME.as_ptr() as *mut ::core::ffi::c_char,
                prefix,
                help,
            );
        }
        free(help as *mut ::core::ffi::c_void);
    } else {
        marked_message_printf(
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            MESSAGE_WELCOME.as_ptr() as *mut ::core::ffi::c_char,
            prefix,
            b":help\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    free(prefix as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn init_defaults() {
    defaults.top_kmap = xstrdup(TOP_KEYMAP.as_ptr());
    defaults.win_gravity = NorthWestGravity;
    defaults.trans_gravity = CenterGravity;
    defaults.maxsize_gravity = CenterGravity;
    defaults.input_window_size = 200 as ::core::ffi::c_int;
    defaults.window_border_width = 1 as ::core::ffi::c_int;
    defaults.bar_x_padding = 4 as ::core::ffi::c_int;
    defaults.bar_y_padding = 0 as ::core::ffi::c_int;
    defaults.bar_location = NorthEastGravity;
    defaults.bar_timeout = 5 as ::core::ffi::c_int;
    defaults.bar_border_width = 1 as ::core::ffi::c_int;
    defaults.bar_in_padding = 0 as ::core::ffi::c_int;
    defaults.frame_indicator_timeout = 1 as ::core::ffi::c_int;
    defaults.frame_resize_unit = 10 as ::core::ffi::c_int;
    defaults.padding_left = 0 as ::core::ffi::c_int;
    defaults.padding_right = 0 as ::core::ffi::c_int;
    defaults.padding_top = 0 as ::core::ffi::c_int;
    defaults.padding_bottom = 0 as ::core::ffi::c_int;
    defaults.font_string = xstrdup(DEFAULT_XFT_FONT.as_ptr());
    defaults.utf8_locale = (strcmp(
        nl_langinfo(CODESET as ::core::ffi::c_int as nl_item),
        b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0) as ::core::ffi::c_int;
    defaults.fgcolor_string = xstrdup(b"black\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.bgcolor_string = xstrdup(b"white\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.fwcolor_string = xstrdup(b"black\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.bwcolor_string = xstrdup(b"black\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.wait_for_key_cursor = 1 as ::core::ffi::c_int;
    defaults.window_fmt = xstrdup(b"%n%s%t\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.info_fmt = xstrdup(b"(%H, %W) %n(%t)\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.frame_fmt = xstrdup(b"Current Frame\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.win_name = WIN_NAME_TITLE;
    defaults.startup_message = 1 as ::core::ffi::c_int;
    defaults.warp = 0 as ::core::ffi::c_int;
    defaults.window_list_style = STYLE_COLUMN;
    defaults.history_size = 20 as ::core::ffi::c_int;
    defaults.history_compaction = True;
    defaults.history_expansion = False;
    defaults.frame_selectors = xstrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
    defaults.maxundos = 20 as ::core::ffi::c_int;
}
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut c: ::core::ffi::c_int = 0;
    let mut cmd: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut cmd_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut display: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut interactive: ::core::ffi::c_uchar = 0 as ::core::ffi::c_uchar;
    let mut alt_rcfile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    setlocale(LC_CTYPE, b"\0" as *const u8 as *const ::core::ffi::c_char);
    if XSupportsLocale() != 0 {
        if XSetLocaleModifiers(b"\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
                600 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"Couldn't set X locale modifiers.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(stdout);
        }
    } else {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"main.c\0" as *const u8 as *const ::core::ffi::c_char,
            603 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"X doesn't seem to support your locale.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        fflush(stdout);
    }
    myargv = argv as *mut *mut ::core::ffi::c_char;
    loop {
        c = getopt_long(
            argc,
            argv as *const *mut ::core::ffi::c_char,
            &raw mut ratpoison_opts as *mut ::core::ffi::c_char,
            &raw mut ratpoison_longopts as *mut option,
            ::core::ptr::null_mut::<::core::ffi::c_int>(),
        );
        if c == -(1 as ::core::ffi::c_int) {
            break;
        }
        match c {
            104 => {
                print_help();
            }
            118 => {
                print_version();
            }
            99 => {
                if cmd.is_null() {
                    cmd = xmalloc(::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                        as *mut *mut ::core::ffi::c_char;
                    cmd_count = 0 as ::core::ffi::c_int;
                } else {
                    cmd = xrealloc(
                        cmd as *mut ::core::ffi::c_void,
                        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                            .wrapping_mul((cmd_count + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut ::core::ffi::c_char;
                }
                let ref mut fresh0 = *cmd.offset(cmd_count as isize);
                *fresh0 = xstrdup(optarg);
                cmd_count += 1;
            }
            100 => {
                display = optarg;
            }
            105 => {
                interactive = 1 as ::core::ffi::c_uchar;
            }
            102 => {
                alt_rcfile = optarg;
            }
            _ => {
                exit(EXIT_FAILURE);
            }
        }
    }
    if optind < argc {
        fprintf(
            stderr,
            b"Error: junk arguments: \0" as *const u8 as *const ::core::ffi::c_char,
        );
        while optind < argc {
            let fresh1 = optind;
            optind = optind + 1;
            fprintf(
                stderr,
                b"%s \0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(fresh1 as isize),
            );
        }
        fputc('\n' as i32, stderr);
        exit(EXIT_FAILURE);
    }
    dpy = XOpenDisplay(display);
    if dpy.is_null() {
        fprintf(
            stderr,
            b"Can't open display\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exit(EXIT_FAILURE);
    }
    set_close_on_exec((*(dpy as _XPrivDisplay)).fd);
    rp_command = XInternAtom(
        dpy,
        b"RP_COMMAND\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    rp_command_request = XInternAtom(
        dpy,
        b"RP_COMMAND_REQUEST\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    rp_command_result = XInternAtom(
        dpy,
        b"RP_COMMAND_RESULT\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    rp_selection = XInternAtom(
        dpy,
        b"RP_SELECTION\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    xa_string = XA_STRING;
    xa_compound_text = XInternAtom(
        dpy,
        b"COMPOUND_TEXT\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    xa_utf8_string = XInternAtom(
        dpy,
        b"UTF8_STRING\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    if cmd_count > 0 as ::core::ffi::c_int {
        let mut j: ::core::ffi::c_int = 0;
        let mut exit_status: ::core::ffi::c_int = EXIT_SUCCESS;
        j = 0 as ::core::ffi::c_int;
        while j < cmd_count {
            if send_command(
                interactive,
                *cmd.offset(j as isize) as *mut ::core::ffi::c_uchar,
            ) == 0
            {
                exit_status = EXIT_FAILURE;
            }
            free(*cmd.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
        free(cmd as *mut ::core::ffi::c_void);
        XCloseDisplay(dpy);
        return exit_status;
    }
    wm_name = XInternAtom(
        dpy,
        b"WM_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    wm_state = XInternAtom(
        dpy,
        b"WM_STATE\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    wm_change_state = XInternAtom(
        dpy,
        b"WM_CHANGE_STATE\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    wm_protocols = XInternAtom(
        dpy,
        b"WM_PROTOCOLS\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    wm_delete = XInternAtom(
        dpy,
        b"WM_DELETE_WINDOW\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    wm_take_focus = XInternAtom(
        dpy,
        b"WM_TAKE_FOCUS\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    wm_colormaps = XInternAtom(
        dpy,
        b"WM_COLORMAP_WINDOWS\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    _net_wm_pid = XInternAtom(
        dpy,
        b"_NET_WM_PID\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    _net_supported = XInternAtom(
        dpy,
        b"_NET_SUPPORTED\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    _net_wm_window_type = XInternAtom(
        dpy,
        b"_NET_WM_WINDOW_TYPE\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    _net_wm_window_type_dialog = XInternAtom(
        dpy,
        b"_NET_WM_WINDOW_TYPE_DIALOG\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    _net_wm_name = XInternAtom(
        dpy,
        b"_NET_WM_NAME\0" as *const u8 as *const ::core::ffi::c_char,
        False,
    );
    XSetErrorHandler(Some(
        handler as unsafe extern "C" fn(*mut Display, *mut XErrorEvent) -> ::core::ffi::c_int,
    ));
    set_sig_handler(
        SIGALRM,
        Some(alrm_handler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
    );
    set_sig_handler(
        SIGTERM,
        Some(sighandler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
    );
    set_sig_handler(
        SIGINT,
        Some(sighandler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
    );
    set_sig_handler(
        SIGHUP,
        Some(hup_handler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
    );
    set_sig_handler(
        SIGCHLD,
        Some(chld_handler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
    );
    putenv(xsprintf(
        b"RATPOISON=%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
    ));
    init_defaults();
    init_xkb();
    init_groups();
    init_window_stuff();
    init_xrandr();
    init_screens();
    init_frame_lists();
    update_modifier_map();
    init_user_commands();
    initialize_default_keybindings();
    history_load();
    scanwins();
    if read_startup_files(alt_rcfile) == -(1 as ::core::ffi::c_int) {
        return EXIT_FAILURE;
    }
    if defaults.startup_message != 0 {
        show_welcome_message();
    }
    if current_window().is_null() {
        set_window_focus((*rp_current_screen).key_window);
    }
    listen_for_events();
    return EXIT_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn clean_up() {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    history_save();
    free_keymaps();
    free_aliases();
    free_user_commands();
    free_bar();
    free_window_stuff();
    free_groups();
    iter = rp_screens.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    tmp = (*iter).next;
    while iter != &raw mut rp_screens {
        list_del(&raw mut (*cur).node);
        screen_free(cur);
        free(cur as *mut ::core::ffi::c_void);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
        tmp = (*iter).next;
    }
    screen_free_final();
    clear_frame_undos();
    numset_free(rp_frame_numset);
    free(defaults.window_fmt as *mut ::core::ffi::c_void);
    XSetInputFocus(
        dpy,
        PointerRoot as Window,
        PointerRoot as ::core::ffi::c_int,
        CurrentTime as Time,
    );
    XCloseDisplay(dpy);
}
#[no_mangle]
pub unsafe extern "C" fn set_extents_of_fontset(mut font: XFontSet) {
    let mut extent: *mut XFontSetExtents = ::core::ptr::null_mut::<XFontSetExtents>();
    extent = XExtentsOfFontSet(font);
    rp_font_ascent = (*extent).max_logical_extent.height as ::core::ffi::c_int
        * 9 as ::core::ffi::c_int
        / 10 as ::core::ffi::c_int;
    rp_font_descent =
        (*extent).max_logical_extent.height as ::core::ffi::c_int / 5 as ::core::ffi::c_int;
    rp_font_width = (*extent).max_logical_extent.width as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn load_query_font_set(
    mut disp: *mut Display,
    mut fontset_name: *const ::core::ffi::c_char,
) -> XFontSet {
    let mut fontset: XFontSet = ::core::ptr::null_mut::<_XOC>();
    let mut missing_charset_count: ::core::ffi::c_int = 0;
    let mut missing_charset_list: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut def_string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    fontset = XCreateFontSet(
        disp,
        fontset_name,
        &raw mut missing_charset_list,
        &raw mut missing_charset_count,
        &raw mut def_string,
    );
    if missing_charset_count != 0 {
        XFreeStringList(missing_charset_list);
    }
    return fontset;
}
pub const SYSCONFDIR: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"/usr/local/etc\0") };
pub fn main() {
    let mut args_strings: Vec<Vec<u8>> = ::std::env::args()
        .map(|arg| {
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_bytes_with_nul()
        })
        .collect();
    let mut args_ptrs: Vec<*mut ::core::ffi::c_char> = args_strings
        .iter_mut()
        .map(|arg| arg.as_mut_ptr() as *mut ::core::ffi::c_char)
        .chain(::core::iter::once(::core::ptr::null_mut()))
        .collect();
    unsafe {
        ::std::process::exit(main_0(
            (args_ptrs.len() - 1) as ::core::ffi::c_int,
            args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
        ) as i32)
    }
}
