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
    fn select(
        __nfds: ::core::ffi::c_int,
        __readfds: *mut fd_set,
        __writefds: *mut fd_set,
        __exceptfds: *mut fd_set,
        __timeout: *mut timeval,
    ) -> ::core::ffi::c_int;
    fn XInternAtom(_: *mut Display, _: *const ::core::ffi::c_char, _: ::core::ffi::c_int) -> Atom;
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
    fn XConfigureWindow(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_uint,
        _: *mut XWindowChanges,
    ) -> ::core::ffi::c_int;
    fn XFlush(_: *mut Display) -> ::core::ffi::c_int;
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
    fn XInstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XMapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XNextEvent(_: *mut Display, _: *mut XEvent) -> ::core::ffi::c_int;
    fn XRefreshKeyboardMapping(_: *mut XMappingEvent) -> ::core::ffi::c_int;
    fn XSendEvent(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_long,
        _: *mut XEvent,
    ) -> ::core::ffi::c_int;
    fn XSync(_: *mut Display, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XmbTextListToTextProperty(
        display: *mut Display,
        list: *mut *mut ::core::ffi::c_char,
        count: ::core::ffi::c_int,
        style: XICCEncodingStyle,
        text_prop_return: *mut XTextProperty,
    ) -> ::core::ffi::c_int;
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn perror(__s: *const ::core::ffi::c_char);
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn putenv(__string: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn alarm(__seconds: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn execvp(
        __file: *const ::core::ffi::c_char,
        __argv: *const *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn execlp(
        __file: *const ::core::ffi::c_char,
        __arg: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn list_del(entry: *mut list_head);
    fn find_keymap(name: *mut ::core::ffi::c_char) -> *mut rp_keymap;
    fn command(interactive: ::core::ffi::c_int, data: *mut ::core::ffi::c_char) -> *mut cmdret;
    fn cmdret_new(success: ::core::ffi::c_int, fmt: *mut ::core::ffi::c_char, ...) -> *mut cmdret;
    fn cmdret_free(ret: *mut cmdret);
    fn find_keybinding(
        keysym: KeySym,
        state: ::core::ffi::c_uint,
        map: *mut rp_keymap,
    ) -> *mut rp_action;
    static mut rp_have_xrandr: ::core::ffi::c_int;
    static mut rp_current_group: *mut rp_group;
    static mut rp_children: list_head;
    static mut defaults: rp_defaults;
    static mut rp_mapped_window: list_head;
    static mut rp_screens: list_head;
    static mut rp_current_screen: *mut rp_screen;
    static mut dpy: *mut Display;
    static mut rp_command: Atom;
    static mut rp_command_request: Atom;
    static mut rp_command_result: Atom;
    static mut wm_change_state: Atom;
    static mut xa_string: Atom;
    static mut xa_compound_text: Atom;
    static mut _net_wm_pid: Atom;
    static mut ignore_badwindow: ::core::ffi::c_int;
    static mut myargv: *mut *mut ::core::ffi::c_char;
    static mut alarm_signalled: ::core::ffi::c_int;
    static mut kill_signalled: ::core::ffi::c_int;
    static mut hup_signalled: ::core::ffi::c_int;
    static mut chld_signalled: ::core::ffi::c_int;
    static mut rp_exec_newwm: *mut ::core::ffi::c_char;
    static mut rp_honour_transient_raise: ::core::ffi::c_int;
    static mut rp_honour_normal_raise: ::core::ffi::c_int;
    static mut rp_honour_transient_map: ::core::ffi::c_int;
    static mut rp_honour_normal_map: ::core::ffi::c_int;
    static mut rp_error_msg: *mut ::core::ffi::c_char;
    static mut rp_key_hook: list_head;
    static mut rp_switch_win_hook: list_head;
    static mut rp_quit_hook: list_head;
    static mut rp_restart_hook: list_head;
    static mut rp_title_changed_hook: list_head;
    static mut selection: rp_xselection;
    fn unmanaged_window(w: Window) -> ::core::ffi::c_int;
    fn unmanage(w: *mut rp_window);
    fn update_window_name(win: *mut rp_window) -> ::core::ffi::c_int;
    fn update_normal_hints(win: *mut rp_window);
    fn update_window_information(win: *mut rp_window);
    fn map_window(win: *mut rp_window);
    fn maximize(win: *mut rp_window);
    fn grab_top_level_keys(w: Window);
    fn ungrab_keys_all_wins();
    fn grab_keys_all_wins();
    fn unhide_all_windows();
    fn withdraw_window(win: *mut rp_window);
    fn add_to_window_list(s: *mut rp_screen, w: Window) -> *mut rp_window;
    fn find_window_in_list(w: Window, list: *mut list_head) -> *mut rp_window;
    fn find_window(w: Window) -> *mut rp_window;
    fn set_active_window(win: *mut rp_window);
    fn goto_window(win: *mut rp_window);
    fn window_name(win: *mut rp_window) -> *mut ::core::ffi::c_char;
    fn find_window_other(screen: *mut rp_screen) -> *mut rp_window;
    fn get_child_info(w: Window) -> *mut rp_child_info;
    fn update_window_names(s: *mut rp_screen, fmt: *mut ::core::ffi::c_char);
    fn hide_bar(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn message(s: *mut ::core::ffi::c_char);
    fn marked_message_printf(
        mark_start: ::core::ffi::c_int,
        mark_end: ::core::ffi::c_int,
        fmt: *mut ::core::ffi::c_char,
        ...
    );
    fn cook_keycode(
        ev: *mut XKeyEvent,
        keysym: *mut KeySym,
        mod_0: *mut ::core::ffi::c_uint,
        keysym_name: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        ignore_bad_mods: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn x11_mask_to_rp_mask(mask: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn update_modifier_map();
    fn cleanup_frame(frame: *mut rp_frame);
    fn find_windows_frame(win: *mut rp_window) -> *mut rp_frame;
    fn current_window() -> *mut rp_window;
    fn set_active_frame(frame: *mut rp_frame, force_indicator: ::core::ffi::c_int);
    fn blank_frame(frame: *mut rp_frame);
    fn hide_frame_indicator();
    fn screen_get_frame(s: *mut rp_screen, frame_num: ::core::ffi::c_int) -> *mut rp_frame;
    fn find_screen(w: Window) -> *mut rp_screen;
    fn activate_screen(s: *mut rp_screen);
    fn deactivate_screen(s: *mut rp_screen);
    fn is_rp_window(w: Window) -> ::core::ffi::c_int;
    fn is_a_root_window(w: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    fn screen_update(
        s: *mut rp_screen,
        left: ::core::ffi::c_int,
        top: ::core::ffi::c_int,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
    );
    fn groups_find_group_by_window(win: *mut rp_window) -> *mut rp_group;
    fn group_find_window(list: *mut list_head, win: *mut rp_window) -> *mut rp_window_elem;
    fn hook_run(hook: *mut list_head);
    fn xrandr_notify(ev: *mut XEvent);
    fn clean_up();
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn xsprintf(fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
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
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type __fd_mask = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fd_set {
    pub __fds_bits: [__fd_mask; 16],
}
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
pub struct XWindowChanges {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub width: ::core::ffi::c_int,
    pub height: ::core::ffi::c_int,
    pub border_width: ::core::ffi::c_int,
    pub sibling: Window,
    pub stack_mode: ::core::ffi::c_int,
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
pub type XICCEncodingStyle = ::core::ffi::c_uint;
pub const XUTF8StringStyle: XICCEncodingStyle = 4;
pub const XStdICCTextStyle: XICCEncodingStyle = 3;
pub const XTextStyle: XICCEncodingStyle = 2;
pub const XCompoundTextStyle: XICCEncodingStyle = 1;
pub const XStringStyle: XICCEncodingStyle = 0;
pub type CARD32 = ::core::ffi::c_uint;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_xselection {
    pub text: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cmdret {
    pub output: *mut ::core::ffi::c_char,
    pub success: ::core::ffi::c_int,
}
pub const None_0: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const KeyPress: ::core::ffi::c_int = 2;
pub const KeyRelease: ::core::ffi::c_int = 3;
pub const MotionNotify: ::core::ffi::c_int = 6;
pub const EnterNotify: ::core::ffi::c_int = 7;
pub const FocusIn: ::core::ffi::c_int = 9;
pub const FocusOut: ::core::ffi::c_int = 10;
pub const Expose: ::core::ffi::c_int = 12;
pub const CreateNotify: ::core::ffi::c_int = 16;
pub const DestroyNotify: ::core::ffi::c_int = 17;
pub const UnmapNotify: ::core::ffi::c_int = 18;
pub const MapNotify: ::core::ffi::c_int = 19;
pub const MapRequest: ::core::ffi::c_int = 20;
pub const ReparentNotify: ::core::ffi::c_int = 21;
pub const ConfigureNotify: ::core::ffi::c_int = 22;
pub const ConfigureRequest: ::core::ffi::c_int = 23;
pub const CirculateRequest: ::core::ffi::c_int = 27;
pub const PropertyNotify: ::core::ffi::c_int = 28;
pub const SelectionClear: ::core::ffi::c_int = 29;
pub const SelectionRequest: ::core::ffi::c_int = 30;
pub const SelectionNotify: ::core::ffi::c_int = 31;
pub const ColormapNotify: ::core::ffi::c_int = 32;
pub const ClientMessage: ::core::ffi::c_int = 33;
pub const MappingNotify: ::core::ffi::c_int = 34;
pub const NotifyGrab: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PropertyNewValue: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const Success: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const CWX: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int;
pub const CWY: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int;
pub const CWWidth: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int;
pub const CWHeight: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int;
pub const CWBorderWidth: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int;
pub const CWStackMode: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int;
pub const Above: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PropModeReplace: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MappingModifier: ::core::ffi::c_int = 0;
pub const MappingKeyboard: ::core::ffi::c_int = 1;
pub const __NFDBITS: ::core::ffi::c_int =
    8 as ::core::ffi::c_int * ::core::mem::size_of::<__fd_mask>() as ::core::ffi::c_int;
pub const XA_WINDOW: Atom = 33 as ::core::ffi::c_int as Atom;
pub const XA_WM_NAME: Atom = 39;
pub const XA_WM_NORMAL_HINTS: Atom = 40;
pub const XA_WM_TRANSIENT_FOR: Atom = 68;
pub const True: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const WithdrawnState: ::core::ffi::c_int = 0;
pub const NormalState: ::core::ffi::c_int = 1;
pub const IconicState: ::core::ffi::c_int = 3;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EXIT_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MESSAGE_RAISE_TRANSIENT: [::core::ffi::c_char; 44] = unsafe {
    ::core::mem::transmute::<[u8; 44], [::core::ffi::c_char; 44]>(
        *b"Raise request from transient window %d (%s)\0",
    )
};
pub const MESSAGE_RAISE_WINDOW: [::core::ffi::c_char; 34] = unsafe {
    ::core::mem::transmute::<[u8; 34], [::core::ffi::c_char; 34]>(
        *b"Raise request from window %d (%s)\0",
    )
};
pub const MESSAGE_RAISE_TRANSIENT_GROUP: [::core::ffi::c_char; 56] = unsafe {
    ::core::mem::transmute::<[u8; 56], [::core::ffi::c_char; 56]>(
        *b"Raise request from transient window %d (%s) in group %s\0",
    )
};
pub const MESSAGE_RAISE_WINDOW_GROUP: [::core::ffi::c_char; 46] = unsafe {
    ::core::mem::transmute::<[u8; 46], [::core::ffi::c_char; 46]>(
        *b"Raise request from window %d (%s) in group %s\0",
    )
};
pub const MESSAGE_MAP_TRANSIENT: [::core::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<[u8; 29], [::core::ffi::c_char; 29]>(
        *b"New transient window %d (%s)\0",
    )
};
pub const MESSAGE_MAP_WINDOW: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"New window %d (%s)\0")
};
pub const MESSAGE_MAP_TRANSIENT_GROUP: [::core::ffi::c_char; 41] = unsafe {
    ::core::mem::transmute::<[u8; 41], [::core::ffi::c_char; 41]>(
        *b"New transient window %d (%s) in group %s\0",
    )
};
pub const MESSAGE_MAP_WINDOW_GROUP: [::core::ffi::c_char; 31] = unsafe {
    ::core::mem::transmute::<[u8; 31], [::core::ffi::c_char; 31]>(
        *b"New window %d (%s) in group %s\0",
    )
};
pub const RET_FAILURE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EMPTY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub static mut rp_current_event: XEvent = _XEvent { type_0: 0 };
#[no_mangle]
pub unsafe extern "C" fn show_rudeness_msg(
    mut win: *mut rp_window,
    mut raised: ::core::ffi::c_int,
) {
    let mut g: *mut rp_group = groups_find_group_by_window(win);
    let mut elem: *mut rp_window_elem = group_find_window(&raw mut (*g).mapped_windows, win);
    if g == rp_current_group {
        if (*win).transient != 0 {
            marked_message_printf(
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                (if raised != 0 {
                    MESSAGE_RAISE_TRANSIENT.as_ptr()
                } else {
                    MESSAGE_MAP_TRANSIENT.as_ptr()
                }) as *mut ::core::ffi::c_char,
                (*elem).number,
                window_name(win),
            );
        } else {
            marked_message_printf(
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                (if raised != 0 {
                    MESSAGE_RAISE_WINDOW.as_ptr()
                } else {
                    MESSAGE_MAP_WINDOW.as_ptr()
                }) as *mut ::core::ffi::c_char,
                (*elem).number,
                window_name(win),
            );
        }
    } else if (*win).transient != 0 {
        marked_message_printf(
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            (if raised != 0 {
                MESSAGE_RAISE_TRANSIENT_GROUP.as_ptr()
            } else {
                MESSAGE_MAP_TRANSIENT_GROUP.as_ptr()
            }) as *mut ::core::ffi::c_char,
            (*elem).number,
            window_name(win),
            (*g).name,
        );
    } else {
        marked_message_printf(
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            (if raised != 0 {
                MESSAGE_RAISE_WINDOW_GROUP.as_ptr()
            } else {
                MESSAGE_MAP_WINDOW_GROUP.as_ptr()
            }) as *mut ::core::ffi::c_char,
            (*elem).number,
            window_name(win),
            (*g).name,
        );
    };
}
unsafe extern "C" fn new_window(mut e: *mut XCreateWindowEvent) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if (*e).override_redirect != 0 {
        return;
    }
    win = find_window((*e).window);
    s = rp_current_screen;
    if is_rp_window((*e).window) != 0 {
        return;
    }
    if !s.is_null()
        && win.is_null()
        && (*e).window != (*s).key_window
        && (*e).window != (*s).bar_window
        && (*e).window != (*s).input_window
        && (*e).window != (*s).frame_window
        && (*e).window != (*s).help_window
    {
        win = add_to_window_list(s, (*e).window);
        update_window_information(win);
    }
}
unsafe extern "C" fn unmap_notify(mut ev: *mut XEvent) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if (*ev).xunmap.event != (*ev).xunmap.window && (*ev).xunmap.send_event != True {
        return;
    }
    win = find_window_in_list((*ev).xunmap.window, &raw mut rp_mapped_window);
    if win.is_null() {
        return;
    }
    match (*win).state {
        IconicState => {
            if (*ev).xunmap.send_event != 0 {
                withdraw_window(win);
            }
        }
        NormalState => {
            frame = find_windows_frame(win);
            if !frame.is_null() {
                cleanup_frame(frame);
                if (*frame).number == (*(*win).scr).current_frame && rp_current_screen == (*win).scr
                {
                    set_active_frame(frame, 0 as ::core::ffi::c_int);
                }
                if (*frame).win_number != EMPTY {
                    hook_run(&raw mut rp_switch_win_hook);
                }
            }
            withdraw_window(win);
        }
        _ => {}
    }
    update_window_names((*win).scr, defaults.window_fmt);
}
unsafe extern "C" fn map_request(mut ev: *mut XEvent) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = find_window((*ev).xmap.window);
    if win.is_null() {
        XMapWindow(dpy, (*ev).xmap.window);
        return;
    }
    match (*win).state {
        WithdrawnState => {
            if unmanaged_window((*win).w) != 0 {
                XMapWindow(dpy, (*win).w);
            } else {
                map_window(win);
            }
        }
        IconicState => {
            if (*win).last_access == 0 as ::core::ffi::c_int {
                if rp_honour_transient_map != 0 && (*win).transient != 0
                    || rp_honour_normal_map != 0 && (*win).transient == 0
                {
                    set_active_window(win);
                }
            } else if rp_honour_transient_raise != 0 && (*win).transient != 0
                || rp_honour_normal_raise != 0 && (*win).transient == 0
            {
                set_active_window(win);
            } else {
                show_rudeness_msg(win, 1 as ::core::ffi::c_int);
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn destroy_window(mut ev: *mut XDestroyWindowEvent) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = find_window((*ev).window);
    if win.is_null() {
        return;
    }
    ignore_badwindow += 1;
    if (*win).state == IconicState {
        withdraw_window(win);
    } else if (*win).state == NormalState {
        let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
        frame = find_windows_frame(win);
        if !frame.is_null() {
            cleanup_frame(frame);
            if (*frame).number == (*(*win).scr).current_frame && rp_current_screen == (*win).scr {
                set_active_frame(frame, 0 as ::core::ffi::c_int);
            }
            if (*frame).win_number != EMPTY {
                hook_run(&raw mut rp_switch_win_hook);
            }
        }
        withdraw_window(win);
    }
    unmanage(win);
    ignore_badwindow -= 1;
}
unsafe extern "C" fn configure_request(mut e: *mut XConfigureRequestEvent) {
    let mut changes: XWindowChanges = XWindowChanges {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
        border_width: 0,
        sibling: 0,
        stack_mode: 0,
    };
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = find_window((*e).window);
    if !win.is_null() {
        if (*e).value_mask & CWStackMode as ::core::ffi::c_ulong != 0 {
            if (*e).detail == Above && (*win).state != WithdrawnState {
                if rp_honour_transient_raise != 0 && (*win).transient != 0
                    || rp_honour_normal_raise != 0 && (*win).transient == 0
                {
                    if (*win).state == IconicState {
                        set_active_window(win);
                    } else if !find_windows_frame(win).is_null() {
                        goto_window(win);
                    }
                } else if current_window() != win {
                    show_rudeness_msg(win, 1 as ::core::ffi::c_int);
                }
            }
        }
        if (*e).value_mask & CWBorderWidth as ::core::ffi::c_ulong != 0 {
            changes.border_width = (*e).border_width;
            (*win).border = (*e).border_width;
        }
        if (*e).value_mask & CWWidth as ::core::ffi::c_ulong != 0 {
            changes.width = (*e).width;
            (*win).width = (*e).width;
        }
        if (*e).value_mask & CWHeight as ::core::ffi::c_ulong != 0 {
            changes.height = (*e).height;
            (*win).height = (*e).height;
        }
        if (*e).value_mask & CWX as ::core::ffi::c_ulong != 0 {
            changes.x = (*e).x;
            (*win).x = (*e).x;
        }
        if (*e).value_mask & CWY as ::core::ffi::c_ulong != 0 {
            changes.y = (*e).y;
            (*win).y = (*e).y;
        }
        if (*e).value_mask
            & (CWX | CWY | CWBorderWidth | CWWidth | CWHeight) as ::core::ffi::c_ulong
            != 0
        {
            XConfigureWindow(
                dpy,
                (*win).w,
                ((*e).value_mask
                    & (CWX | CWY | CWBorderWidth | CWWidth | CWHeight) as ::core::ffi::c_ulong)
                    as ::core::ffi::c_uint,
                &raw mut changes,
            );
            XSync(dpy, False);
            if (*win).state == NormalState {
                maximize(win);
            }
        }
    } else {
        if (*e).value_mask & CWX as ::core::ffi::c_ulong != 0 {
            changes.x = (*e).x;
        }
        if (*e).value_mask & CWY as ::core::ffi::c_ulong != 0 {
            changes.x = (*e).x;
        }
        if (*e).value_mask & CWWidth as ::core::ffi::c_ulong != 0 {
            changes.x = (*e).x;
        }
        if (*e).value_mask & CWHeight as ::core::ffi::c_ulong != 0 {
            changes.x = (*e).x;
        }
        if (*e).value_mask & CWBorderWidth as ::core::ffi::c_ulong != 0 {
            changes.x = (*e).x;
        }
        XConfigureWindow(
            dpy,
            (*e).window,
            ((*e).value_mask
                & (CWX | CWY | CWBorderWidth | CWWidth | CWHeight) as ::core::ffi::c_ulong)
                as ::core::ffi::c_uint,
            &raw mut changes,
        );
    };
}
unsafe extern "C" fn client_msg(mut ev: *mut XClientMessageEvent) {
    if (*ev).message_type == wm_change_state {
        let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
        win = find_window((*ev).window);
        if win.is_null() {
            return;
        }
        if (*ev).format == 32 as ::core::ffi::c_int
            && (*ev).data.l[0 as ::core::ffi::c_int as usize] == IconicState as ::core::ffi::c_long
        {
            if (*win).state == NormalState {
                let mut w: *mut rp_window = find_window_other((*win).scr);
                if !w.is_null() {
                    set_active_window(w);
                } else {
                    blank_frame(screen_get_frame((*win).scr, (*(*win).scr).current_frame));
                }
            }
        } else {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"events.c\0" as *const u8 as *const ::core::ffi::c_char,
                374 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"Non-standard WM_CHANGE_STATE format\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(stdout);
        }
    }
}
unsafe extern "C" fn handle_key(
    mut ks: KeySym,
    mut mod_0: ::core::ffi::c_uint,
    mut s: *mut rp_screen,
) {
    let mut key_action: *mut rp_action = ::core::ptr::null_mut::<rp_action>();
    let mut map: *mut rp_keymap = find_keymap(defaults.top_kmap);
    if map.is_null() {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"events.c\0" as *const u8 as *const ::core::ffi::c_char,
            387 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"Unable to find %s keymap\n\0" as *const u8 as *const ::core::ffi::c_char,
            defaults.top_kmap,
        );
        fflush(stdout);
        return;
    }
    if defaults.bar_timeout > 0 as ::core::ffi::c_int {
        hide_bar(s);
    }
    hide_frame_indicator();
    alarm(0 as ::core::ffi::c_uint);
    alarm_signalled = 0 as ::core::ffi::c_int;
    hook_run(&raw mut rp_key_hook);
    key_action = find_keybinding(ks, x11_mask_to_rp_mask(mod_0), map);
    if !key_action.is_null() {
        let mut result: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        result = command(1 as ::core::ffi::c_int, (*key_action).data);
        if !result.is_null() {
            if !(*result).output.is_null() {
                message((*result).output);
            }
            cmdret_free(result);
        }
    }
}
unsafe extern "C" fn key_press(mut ev: *mut XEvent) {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut modifier: ::core::ffi::c_uint = 0;
    let mut ks: KeySym = 0;
    s = rp_current_screen;
    if s.is_null() {
        return;
    }
    modifier = (*ev).xkey.state;
    cook_keycode(
        &raw mut (*ev).xkey,
        &raw mut ks,
        &raw mut modifier,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    handle_key(ks, modifier, s);
}
unsafe extern "C" fn execute_remote_command(mut w: Window) -> *mut cmdret {
    let mut status: ::core::ffi::c_int = 0;
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut type_ret: Atom = 0;
    let mut format_ret: ::core::ffi::c_int = 0;
    let mut nitems: ::core::ffi::c_ulong = 0;
    let mut bytes_after: ::core::ffi::c_ulong = 0;
    let mut req: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    status = XGetWindowProperty(
        dpy,
        w,
        rp_command,
        0 as ::core::ffi::c_long,
        0 as ::core::ffi::c_long,
        False,
        xa_string,
        &raw mut type_ret,
        &raw mut format_ret,
        &raw mut nitems,
        &raw mut bytes_after,
        &raw mut req,
    );
    if status != Success || req.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"Couldn't get RP_COMMAND Property\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    XFree(req as *mut ::core::ffi::c_void);
    status = XGetWindowProperty(
        dpy,
        w,
        rp_command,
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
        True,
        xa_string,
        &raw mut type_ret,
        &raw mut format_ret,
        &raw mut nitems,
        &raw mut bytes_after,
        &raw mut req,
    );
    if status != Success || req.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"Couldn't get RP_COMMAND Property\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    ret = command(
        *req.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int,
        req.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uchar
            as *mut ::core::ffi::c_char,
    );
    XFree(req as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn receive_command(mut root: Window) {
    let mut cmd_ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut type_ret: Atom = 0;
    let mut format_ret: ::core::ffi::c_int = 0;
    let mut nitems: ::core::ffi::c_ulong = 0;
    let mut bytes_after: ::core::ffi::c_ulong = 0;
    let mut prop_return: *mut ::core::ffi::c_uchar =
        ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut offset: ::core::ffi::c_int = 0;
    offset = 0 as ::core::ffi::c_int;
    loop {
        let mut ret: ::core::ffi::c_int = 0;
        let mut length: ::core::ffi::c_int = 0;
        let mut w: Window = 0;
        length = (::core::mem::size_of::<Window>() as usize)
            .wrapping_div(4 as usize)
            .wrapping_add(
                (if (::core::mem::size_of::<Window>() as usize).wrapping_rem(4 as usize) != 0 {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as usize,
            ) as ::core::ffi::c_int;
        ret = XGetWindowProperty(
            dpy,
            root,
            rp_command_request,
            offset as ::core::ffi::c_long,
            length as ::core::ffi::c_long,
            True,
            XA_WINDOW,
            &raw mut type_ret,
            &raw mut format_ret,
            &raw mut nitems,
            &raw mut bytes_after,
            &raw mut prop_return,
        );
        offset += length;
        if ret != Success {
            printf(
                b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                b"events.c\0" as *const u8 as *const ::core::ffi::c_char,
                537 as ::core::ffi::c_int,
                b"error\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b"XGetWindowProperty Failed\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(stdout);
            if !prop_return.is_null() {
                XFree(prop_return as *mut ::core::ffi::c_void);
            }
            break;
        } else {
            if prop_return.is_null() {
                break;
            }
            w = *(prop_return as *mut Window);
            XFree(prop_return as *mut ::core::ffi::c_void);
            cmd_ret = execute_remote_command(w);
            if !(*cmd_ret).output.is_null() {
                result = xsprintf(
                    b"%c%s\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    if (*cmd_ret).success != 0 {
                        '1' as i32
                    } else {
                        '0' as i32
                    },
                    (*cmd_ret).output,
                );
            } else if (*cmd_ret).success == 0 {
                result = xstrdup(b"0\0" as *const u8 as *const ::core::ffi::c_char);
            } else {
                result = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            if !result.is_null() {
                XChangeProperty(
                    dpy,
                    w,
                    rp_command_result,
                    xa_string,
                    8 as ::core::ffi::c_int,
                    PropModeReplace,
                    result as *mut ::core::ffi::c_uchar,
                    strlen(result) as ::core::ffi::c_int,
                );
            } else {
                XChangeProperty(
                    dpy,
                    w,
                    rp_command_result,
                    xa_string,
                    8 as ::core::ffi::c_int,
                    PropModeReplace,
                    ::core::ptr::null::<::core::ffi::c_uchar>(),
                    0 as ::core::ffi::c_int,
                );
            }
            free(result as *mut ::core::ffi::c_void);
            cmdret_free(cmd_ret);
            if !(bytes_after > 0 as ::core::ffi::c_ulong) {
                break;
            }
        }
    }
}
unsafe extern "C" fn property_notify(mut ev: *mut XEvent) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if (*ev).xproperty.atom == rp_command_request
        && is_a_root_window((*ev).xproperty.window as ::core::ffi::c_uint) != 0
        && (*ev).xproperty.state == PropertyNewValue
    {
        receive_command((*ev).xproperty.window);
    }
    win = find_window((*ev).xproperty.window);
    if !win.is_null() {
        if (*ev).xproperty.atom == _net_wm_pid {
            let mut child_info: *mut rp_child_info = ::core::ptr::null_mut::<rp_child_info>();
            child_info = get_child_info((*win).w);
            if !child_info.is_null() && (*child_info).window_mapped == 0 {
                if !(*child_info).frame.is_null() {
                    (*win).intended_frame_number = (*(*child_info).frame).number;
                    (*child_info).window_mapped = 1 as ::core::ffi::c_int;
                }
            }
        } else {
            match (*ev).xproperty.atom {
                XA_WM_NAME => {
                    if update_window_name(win) != 0 {
                        update_window_names((*win).scr, defaults.window_fmt);
                        hook_run(&raw mut rp_title_changed_hook);
                    }
                }
                XA_WM_NORMAL_HINTS => {
                    update_normal_hints(win);
                    if (*win).state == NormalState {
                        maximize(win);
                    }
                }
                XA_WM_TRANSIENT_FOR => {
                    (*win).transient =
                        XGetTransientForHint(dpy, (*win).w, &raw mut (*win).transient_for);
                }
                _ => {}
            }
        }
    }
}
unsafe extern "C" fn colormap_notify(mut ev: *mut XEvent) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = find_window((*ev).xcolormap.window);
    if !win.is_null() {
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
        ignore_badwindow += 1;
        XGetWindowAttributes(dpy, (*win).w, &raw mut attr);
        (*win).colormap = attr.colormap;
        if win == current_window() && (*rp_current_screen).bar_is_raised == 0 {
            XInstallColormap(dpy, (*win).colormap);
        }
        ignore_badwindow -= 1;
    }
}
unsafe extern "C" fn focus_change(mut ev: *mut XFocusChangeEvent) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if (*ev).mode != NotifyGrab {
        return;
    }
    win = find_window((*ev).window);
    if !win.is_null() {
        grab_top_level_keys((*win).w);
    }
}
unsafe extern "C" fn mapping_notify(mut ev: *mut XMappingEvent) {
    ungrab_keys_all_wins();
    let mut current_block_2: u64;
    match (*ev).request {
        MappingModifier => {
            update_modifier_map();
            current_block_2 = 14545682511411385177;
        }
        MappingKeyboard => {
            current_block_2 = 14545682511411385177;
        }
        _ => {
            current_block_2 = 10680521327981672866;
        }
    }
    match current_block_2 {
        14545682511411385177 => {
            XRefreshKeyboardMapping(ev);
        }
        _ => {}
    }
    grab_keys_all_wins();
}
unsafe extern "C" fn configure_notify(mut ev: *mut XConfigureEvent) {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    s = find_screen((*ev).window);
    if !s.is_null() {
        screen_update(s, (*ev).x, (*ev).y, (*ev).width, (*ev).height);
    }
}
unsafe extern "C" fn selection_request(mut rq: *mut XSelectionRequestEvent) {
    let mut ev: XEvent = _XEvent { type_0: 0 };
    let mut target_list: [CARD32; 4] = [0; 4];
    let mut target: Atom = 0;
    static mut xa_targets: Atom = None_0 as Atom;
    static mut xa_text: Atom = None_0 as Atom;
    let mut ct: XTextProperty = XTextProperty {
        value: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        encoding: 0,
        format: 0,
        nitems: 0,
    };
    let mut style: XICCEncodingStyle = XStringStyle;
    let mut cl: [*mut ::core::ffi::c_char; 4] = [::core::ptr::null_mut::<::core::ffi::c_char>(); 4];
    if xa_text == None_0 as Atom {
        xa_text = XInternAtom(
            dpy,
            b"TEXT\0" as *const u8 as *const ::core::ffi::c_char,
            False,
        );
    }
    if xa_targets == None_0 as Atom {
        xa_targets = XInternAtom(
            dpy,
            b"TARGETS\0" as *const u8 as *const ::core::ffi::c_char,
            False,
        );
    }
    ev.xselection.type_0 = SelectionNotify;
    ev.xselection.property = None_0 as Atom;
    ev.xselection.display = (*rq).display;
    ev.xselection.requestor = (*rq).requestor;
    ev.xselection.selection = (*rq).selection;
    ev.xselection.target = (*rq).target;
    ev.xselection.time = (*rq).time;
    if (*rq).target == xa_targets {
        target_list[0 as ::core::ffi::c_int as usize] = xa_targets as CARD32;
        target_list[1 as ::core::ffi::c_int as usize] = xa_string as CARD32;
        target_list[2 as ::core::ffi::c_int as usize] = xa_text as CARD32;
        target_list[3 as ::core::ffi::c_int as usize] = xa_compound_text as CARD32;
        XChangeProperty(
            dpy,
            (*rq).requestor,
            (*rq).property,
            (*rq).target,
            (8 as usize).wrapping_mul(::core::mem::size_of::<CARD32>() as usize)
                as ::core::ffi::c_int,
            PropModeReplace,
            &raw mut target_list as *mut CARD32 as *mut ::core::ffi::c_uchar,
            (::core::mem::size_of::<[CARD32; 4]>() as usize)
                .wrapping_div(::core::mem::size_of::<CARD32>() as usize)
                as ::core::ffi::c_int,
        );
        ev.xselection.property = (*rq).property;
    } else if (*rq).target == xa_string
        || (*rq).target == xa_compound_text
        || (*rq).target == xa_text
    {
        if (*rq).target == xa_string {
            style = XStringStyle;
            target = xa_string;
        } else {
            target = xa_compound_text;
            style = (if (*rq).target == xa_compound_text {
                XCompoundTextStyle as ::core::ffi::c_int
            } else {
                XStdICCTextStyle as ::core::ffi::c_int
            }) as XICCEncodingStyle;
        }
        cl[0 as ::core::ffi::c_int as usize] = selection.text;
        XmbTextListToTextProperty(
            dpy,
            &raw mut cl as *mut *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
            style,
            &raw mut ct,
        );
        XChangeProperty(
            dpy,
            (*rq).requestor,
            (*rq).property,
            target,
            8 as ::core::ffi::c_int,
            PropModeReplace,
            ct.value,
            ct.nitems as ::core::ffi::c_int,
        );
        ev.xselection.property = (*rq).property;
    }
    XSendEvent(
        dpy,
        (*rq).requestor,
        False,
        0 as ::core::ffi::c_long,
        &raw mut ev,
    );
}
unsafe extern "C" fn selection_clear() {
    free(selection.text as *mut ::core::ffi::c_void);
    selection.text = ::core::ptr::null_mut::<::core::ffi::c_char>();
    selection.len = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn delegate_event(mut ev: *mut XEvent) {
    if rp_have_xrandr != 0 {
        xrandr_notify(ev);
    }
    match (*ev).type_0 {
        ConfigureRequest => {
            configure_request(&raw mut (*ev).xconfigurerequest);
        }
        CreateNotify => {
            new_window(&raw mut (*ev).xcreatewindow);
        }
        DestroyNotify => {
            destroy_window(&raw mut (*ev).xdestroywindow);
        }
        ClientMessage => {
            client_msg(&raw mut (*ev).xclient);
        }
        ColormapNotify => {
            colormap_notify(ev);
        }
        PropertyNotify => {
            property_notify(ev);
        }
        MapRequest => {
            map_request(ev);
        }
        KeyPress => {
            key_press(ev);
        }
        UnmapNotify => {
            unmap_notify(ev);
        }
        FocusOut => {
            focus_change(&raw mut (*ev).xfocus);
        }
        FocusIn => {
            focus_change(&raw mut (*ev).xfocus);
        }
        MappingNotify => {
            mapping_notify(&raw mut (*ev).xmapping);
        }
        SelectionRequest => {
            selection_request(&raw mut (*ev).xselectionrequest);
        }
        SelectionClear => {
            selection_clear();
        }
        ConfigureNotify => {
            if rp_have_xrandr == 0 {
                configure_notify(&raw mut (*ev).xconfigure);
            }
        }
        MapNotify | Expose | MotionNotify | KeyRelease | ReparentNotify | EnterNotify
        | SelectionNotify | CirculateRequest | _ => {}
    };
}
unsafe extern "C" fn handle_signals() {
    if alarm_signalled > 0 as ::core::ffi::c_int {
        let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
        if defaults.bar_timeout > 0 as ::core::ffi::c_int {
            cur = ({
                let mut __mptr: *const list_head = rp_screens.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
            while &raw mut (*cur).node != &raw mut rp_screens {
                hide_bar(cur);
                cur = ({
                    let mut __mptr: *const list_head = (*cur).node.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(176 as ::core::ffi::c_ulong as isize))
                        as *mut rp_screen
                }) as *mut rp_screen;
            }
        }
        hide_frame_indicator();
        alarm_signalled = 0 as ::core::ffi::c_int;
    }
    if chld_signalled > 0 as ::core::ffi::c_int {
        let mut cur_0: *mut rp_child_info = ::core::ptr::null_mut::<rp_child_info>();
        let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
        let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
        iter = rp_children.next;
        cur_0 = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_child_info
        }) as *mut rp_child_info;
        tmp = (*iter).next;
        while iter != &raw mut rp_children {
            if (*cur_0).terminated != 0 {
                if (*cur_0).status != 0 as ::core::ffi::c_int {
                    marked_message_printf(
                        0 as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                        b"/bin/sh -c \"%s\" finished (%d)\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (*cur_0).cmd,
                        (*cur_0).status,
                    );
                }
                list_del(&raw mut (*cur_0).node);
                free((*cur_0).cmd as *mut ::core::ffi::c_void);
                free(cur_0 as *mut ::core::ffi::c_void);
            }
            iter = tmp;
            cur_0 = ({
                let mut __mptr: *const list_head = iter;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_child_info
            }) as *mut rp_child_info;
            tmp = (*iter).next;
        }
        chld_signalled = 0 as ::core::ffi::c_int;
    }
    if !rp_exec_newwm.is_null() {
        let mut cur_1: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
        putenv((*rp_current_screen).display_string);
        unhide_all_windows();
        XSync(dpy, False);
        cur_1 = ({
            let mut __mptr: *const list_head = rp_screens.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
        while &raw mut (*cur_1).node != &raw mut rp_screens {
            deactivate_screen(cur_1);
            cur_1 = ({
                let mut __mptr: *const list_head = (*cur_1).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
        execlp(
            rp_exec_newwm,
            rp_exec_newwm,
            NULL as *mut ::core::ffi::c_char,
        );
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"events.c\0" as *const u8 as *const ::core::ffi::c_char,
            951 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"exec %s \0" as *const u8 as *const ::core::ffi::c_char,
            rp_exec_newwm,
        );
        fflush(stdout);
        perror(b" failed\0" as *const u8 as *const ::core::ffi::c_char);
        free(rp_exec_newwm as *mut ::core::ffi::c_void);
        rp_exec_newwm = ::core::ptr::null_mut::<::core::ffi::c_char>();
        cur_1 = ({
            let mut __mptr: *const list_head = rp_screens.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
        while &raw mut (*cur_1).node != &raw mut rp_screens {
            activate_screen(cur_1);
            cur_1 = ({
                let mut __mptr: *const list_head = (*cur_1).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
    }
    if hup_signalled > 0 as ::core::ffi::c_int {
        hook_run(&raw mut rp_restart_hook);
        clean_up();
        execvp(
            *myargv.offset(0 as ::core::ffi::c_int as isize),
            myargv as *const *mut ::core::ffi::c_char,
        );
    }
    if kill_signalled > 0 as ::core::ffi::c_int {
        hook_run(&raw mut rp_quit_hook);
        clean_up();
        exit(EXIT_SUCCESS);
    }
    if !rp_error_msg.is_null() {
        marked_message_printf(
            0 as ::core::ffi::c_int,
            6 as ::core::ffi::c_int,
            b"ERROR: %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            rp_error_msg,
        );
        free(rp_error_msg as *mut ::core::ffi::c_void);
        rp_error_msg = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn listen_for_events() {
    let mut x_fd: ::core::ffi::c_int = 0;
    let mut fds: fd_set = fd_set {
        __fds_bits: [0; 16],
    };
    x_fd = (*(dpy as _XPrivDisplay)).fd;
    let mut __i: ::core::ffi::c_uint = 0;
    let mut __arr: *mut fd_set = &raw mut fds;
    __i = 0 as ::core::ffi::c_uint;
    while (__i as usize)
        < (::core::mem::size_of::<fd_set>() as usize)
            .wrapping_div(::core::mem::size_of::<__fd_mask>() as usize)
    {
        (*__arr).__fds_bits[__i as usize] = 0 as __fd_mask;
        __i = __i.wrapping_add(1);
    }
    loop {
        handle_signals();
        fds.__fds_bits[(x_fd / __NFDBITS) as usize] |=
            ((1 as ::core::ffi::c_ulong) << x_fd % __NFDBITS) as __fd_mask;
        XFlush(dpy);
        if (*(dpy as _XPrivDisplay)).qlen > 0 as ::core::ffi::c_int
            || select(
                x_fd + 1 as ::core::ffi::c_int,
                &raw mut fds,
                ::core::ptr::null_mut::<fd_set>(),
                ::core::ptr::null_mut::<fd_set>(),
                ::core::ptr::null_mut::<timeval>(),
            ) == 1 as ::core::ffi::c_int
        {
            XNextEvent(dpy, &raw mut rp_current_event);
            delegate_event(&raw mut rp_current_event);
            XSync(dpy, False);
        }
    }
}
