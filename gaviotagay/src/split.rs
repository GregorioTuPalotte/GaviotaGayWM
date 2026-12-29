extern "C" {
    pub type _XGC;
    pub type _XDisplay;
    pub type _XOC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn alarm(__seconds: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XClearWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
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
    fn XUnmapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn list_size(list: *mut list_head) -> ::core::ffi::c_int;
    fn list_del(entry: *mut list_head);
    fn list_add_tail(new: *mut list_head, head: *mut list_head);
    fn list_add(new: *mut list_head, head: *mut list_head);
    static mut rp_have_xrandr: ::core::ffi::c_int;
    static mut rp_current_group: *mut rp_group;
    static mut defaults: rp_defaults;
    static mut rp_mapped_window: list_head;
    static mut rp_screens: list_head;
    static mut rp_current_screen: *mut rp_screen;
    static mut dpy: *mut Display;
    static mut rp_switch_frame_hook: list_head;
    static mut rp_switch_screen_hook: list_head;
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
    fn window_is_transient(win: *mut rp_window) -> ::core::ffi::c_int;
    fn maximize(win: *mut rp_window);
    fn hide_window(win: *mut rp_window);
    fn unhide_window(win: *mut rp_window);
    fn hide_others(win: *mut rp_window);
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free(b: *mut sbuf);
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn give_window_focus(win: *mut rp_window, last_win: *mut rp_window);
    fn find_window_other(screen: *mut rp_screen) -> *mut rp_window;
    fn find_window_number(n: ::core::ffi::c_int) -> *mut rp_window;
    fn update_window_names(s: *mut rp_screen, fmt: *mut ::core::ffi::c_char);
    fn update_bar(s: *mut rp_screen);
    fn frame_resize_down(frame: *mut rp_frame, amount: ::core::ffi::c_int);
    fn frame_resize_up(frame: *mut rp_frame, amount: ::core::ffi::c_int);
    fn frame_resize_right(frame: *mut rp_frame, amount: ::core::ffi::c_int);
    fn frame_resize_left(frame: *mut rp_frame, amount: ::core::ffi::c_int);
    fn frame_height(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_width(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_bottom(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_right(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_top(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_left(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_bottom_abs(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_right_abs(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_top_abs(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_left_abs(frame: *mut rp_frame) -> ::core::ffi::c_int;
    fn frame_new(s: *mut rp_screen) -> *mut rp_frame;
    fn frame_free(s: *mut rp_screen, f: *mut rp_frame);
    fn screen_bottom(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn screen_top(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn screen_right(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn screen_left(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn screen_height(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn screen_width(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn screen_copy_frameset(s: *mut rp_screen) -> *mut list_head;
    fn screen_restore_frameset(s: *mut rp_screen, head: *mut list_head);
    fn frameset_free(head: *mut list_head);
    fn screen_get_frame(s: *mut rp_screen, frame_num: ::core::ffi::c_int) -> *mut rp_frame;
    fn groups_find_group_by_window(win: *mut rp_window) -> *mut rp_group;
    fn group_find_window(list: *mut list_head, win: *mut rp_window) -> *mut rp_window_elem;
    fn hook_run(hook: *mut list_head);
    fn format_string(
        fmt: *mut ::core::ffi::c_char,
        win_elem: *mut rp_window_elem,
        buffer: *mut sbuf,
    );
}
pub type size_t = usize;
pub type XID = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Drawable = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type GC = *mut _XGC;
pub type Display = _XDisplay;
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
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PMinSize: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 4 as ::core::ffi::c_int;
pub const EMPTY_FRAME_MESSAGE: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"Current Frame\0") };
pub const EMPTY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STYLE_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const VERTICALLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const HORIZONTALLY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn update_last_access(mut frame: *mut rp_frame) {
    static mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    (*frame).last_access = counter;
    counter += 1;
}
#[no_mangle]
pub unsafe extern "C" fn current_frame() -> *mut rp_frame {
    let mut s: *mut rp_screen = rp_current_screen;
    return screen_get_frame(s, (*s).current_frame);
}
#[no_mangle]
pub unsafe extern "C" fn cleanup_frame(mut frame: *mut rp_frame) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    screen = frames_screen(frame);
    win = find_window_other(screen);
    if win.is_null() {
        set_frames_window(frame, ::core::ptr::null_mut::<rp_window>());
        return;
    }
    set_frames_window(frame, win);
    maximize(win);
    unhide_window(win);
    if window_is_transient(win) == 0 {
        hide_others(win);
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_frames_window(
    mut frame: *mut rp_frame,
    mut win: *mut rp_window,
) -> *mut rp_window {
    let mut last_win: ::core::ffi::c_int = 0;
    last_win = (*frame).win_number;
    if !win.is_null() {
        (*frame).win_number = (*win).number;
        (*win).frame_number = (*frame).number;
        (*win).scr = frames_screen(frame);
    } else {
        (*frame).win_number = EMPTY;
    }
    return find_window_number(last_win);
}
#[no_mangle]
pub unsafe extern "C" fn frames_screen(mut frame: *mut rp_frame) -> *mut rp_screen {
    let mut cur_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        cur_frame = ({
            let mut __mptr: *const list_head = (*cur_screen).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur_frame).node != &raw mut (*cur_screen).frames {
            if frame == cur_frame {
                return cur_screen;
            }
            cur_frame = ({
                let mut __mptr: *const list_head = (*cur_frame).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_screen>();
}
#[no_mangle]
pub unsafe extern "C" fn maximize_all_windows_in_frame(mut frame: *mut rp_frame) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*win).node != &raw mut rp_mapped_window {
        if (*win).frame_number == (*frame).number {
            maximize(win);
        }
        win = ({
            let mut __mptr: *const list_head = (*win).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
}
unsafe extern "C" fn maximize_frame(mut frame: *mut rp_frame) {
    let mut s: *mut rp_screen = frames_screen(frame);
    (*frame).x = defaults.padding_left;
    (*frame).y = defaults.padding_top;
    (*frame).width = screen_width(s);
    (*frame).height = screen_height(s);
}
unsafe extern "C" fn create_initial_frame(mut screen: *mut rp_screen) {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = frame_new(screen);
    (*screen).current_frame = (*frame).number;
    list_add_tail(&raw mut (*frame).node, &raw mut (*screen).frames);
    update_last_access(frame);
    maximize_frame(frame);
    set_frames_window(frame, ::core::ptr::null_mut::<rp_window>());
}
#[no_mangle]
pub unsafe extern "C" fn init_frame_lists() {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        init_frame_list(cur);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_frame_list(mut screen: *mut rp_screen) {
    (*screen).frames.next = &raw mut (*screen).frames;
    (*screen).frames.prev = &raw mut (*screen).frames;
    create_initial_frame(screen);
}
#[no_mangle]
pub unsafe extern "C" fn find_last_frame() -> *mut rp_frame {
    let mut cur_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut last: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut last_access: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        cur_frame = ({
            let mut __mptr: *const list_head = (*cur_screen).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur_frame).node != &raw mut (*cur_screen).frames {
            if (*cur_frame).number != (*rp_current_screen).current_frame
                && (*cur_frame).last_access > last_access
            {
                last_access = (*cur_frame).last_access;
                last = cur_frame;
            }
            cur_frame = ({
                let mut __mptr: *const list_head = (*cur_frame).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return last;
}
#[no_mangle]
pub unsafe extern "C" fn find_windows_frame(mut win: *mut rp_window) -> *mut rp_frame {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    s = (*win).scr;
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        if (*cur).win_number == (*win).number {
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
pub unsafe extern "C" fn num_frames(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    return list_size(&raw mut (*s).frames);
}
#[no_mangle]
pub unsafe extern "C" fn find_frame_next(mut frame: *mut rp_frame) -> *mut rp_frame {
    if frame.is_null() {
        return ::core::ptr::null_mut::<rp_frame>();
    }
    return ({
        let mut ret: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
        let mut a_head: *mut list_head = &raw mut (*(frames_screen
            as unsafe extern "C" fn(*mut rp_frame) -> *mut rp_screen)(
            frame
        ))
        .frames;
        if (*frame).node.next == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*frame).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        ret
    });
}
#[no_mangle]
pub unsafe extern "C" fn find_frame_prev(mut frame: *mut rp_frame) -> *mut rp_frame {
    if frame.is_null() {
        return ::core::ptr::null_mut::<rp_frame>();
    }
    return ({
        let mut ret: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
        let mut a_head: *mut list_head = &raw mut (*(frames_screen
            as unsafe extern "C" fn(*mut rp_frame) -> *mut rp_screen)(
            frame
        ))
        .frames;
        if (*frame).node.prev == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*frame).node.prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        ret
    });
}
#[no_mangle]
pub unsafe extern "C" fn current_window() -> *mut rp_window {
    return find_window_number((*current_frame()).win_number);
}
unsafe extern "C" fn window_fits_in_frame(
    mut win: *mut rp_window,
    mut frame: *mut rp_frame,
) -> ::core::ffi::c_int {
    if (*(*win).hints).flags & PMinSize != 0 {
        if (*(*win).hints).min_width > (*frame).width
            || (*(*win).hints).min_height > (*frame).height
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn find_window_for_frame(mut frame: *mut rp_frame) -> *mut rp_window {
    let mut s: *mut rp_screen = frames_screen(frame);
    let mut last_access: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut most_recent: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = (*rp_current_group).mapped_windows.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != &raw mut (*rp_current_group).mapped_windows {
        if ((*(*cur).win).scr == s || rp_have_xrandr != 0)
            && (*cur).win != current_window()
            && find_windows_frame((*cur).win).is_null()
            && (*(*cur).win).last_access >= last_access
            && window_fits_in_frame((*cur).win, frame) != 0
            && (*(*cur).win).frame_number == EMPTY
        {
            most_recent = cur;
            last_access = (*(*cur).win).last_access;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
    }
    if !most_recent.is_null() {
        return (*most_recent).win;
    }
    return ::core::ptr::null_mut::<rp_window>();
}
unsafe extern "C" fn split_frame(
    mut frame: *mut rp_frame,
    mut way: ::core::ffi::c_int,
    mut pixels: ::core::ffi::c_int,
) {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut new_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    s = frames_screen(frame);
    new_frame = frame_new(s);
    list_add(
        &raw mut (*new_frame).node,
        &raw mut (*(current_frame as unsafe extern "C" fn() -> *mut rp_frame)()).node,
    );
    set_frames_window(new_frame, ::core::ptr::null_mut::<rp_window>());
    if way == HORIZONTALLY {
        (*new_frame).x = (*frame).x;
        (*new_frame).y = (*frame).y + pixels;
        (*new_frame).width = (*frame).width;
        (*new_frame).height = (*frame).height - pixels;
        (*frame).height = pixels;
    } else {
        (*new_frame).x = (*frame).x + pixels;
        (*new_frame).y = (*frame).y;
        (*new_frame).width = (*frame).width - pixels;
        (*new_frame).height = (*frame).height;
        (*frame).width = pixels;
    }
    win = find_window_for_frame(new_frame);
    if !win.is_null() {
        set_frames_window(new_frame, win);
        maximize(win);
        unhide_window(win);
        XRaiseWindow(dpy, (*win).w);
    } else {
        set_frames_window(new_frame, ::core::ptr::null_mut::<rp_window>());
    }
    if (*frame).win_number != EMPTY {
        maximize_all_windows_in_frame(frame);
        XRaiseWindow(dpy, (*find_window_number((*frame).win_number)).w);
    }
    update_bar(s);
    show_frame_indicator(0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn v_split_frame(mut frame: *mut rp_frame, mut pixels: ::core::ffi::c_int) {
    split_frame(frame, VERTICALLY, pixels);
}
#[no_mangle]
pub unsafe extern "C" fn h_split_frame(mut frame: *mut rp_frame, mut pixels: ::core::ffi::c_int) {
    split_frame(frame, HORIZONTALLY, pixels);
}
#[no_mangle]
pub unsafe extern "C" fn remove_all_splits() {
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut s: *mut rp_screen = rp_current_screen;
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*win).node != &raw mut rp_mapped_window {
        if (*win).frame_number != (*s).current_frame && (*win).scr == s {
            hide_window(win);
        }
        win = ({
            let mut __mptr: *const list_head = (*win).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    iter = (*s).frames.next;
    frame = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    tmp = (*iter).next;
    while iter != &raw mut (*s).frames {
        if (*frame).number != (*s).current_frame {
            list_del(&raw mut (*frame).node);
            frame_free(s, frame);
        }
        iter = tmp;
        frame = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        tmp = (*iter).next;
    }
    maximize_frame(current_frame());
    maximize_all_windows_in_frame(current_frame());
}
#[no_mangle]
pub unsafe extern "C" fn resize_shrink_to_window(mut frame: *mut rp_frame) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if (*frame).win_number == EMPTY {
        return;
    }
    win = find_window_number((*frame).win_number);
    resize_frame_horizontally(
        frame,
        (*win).width + (*win).border * 2 as ::core::ffi::c_int - (*frame).width,
    );
    resize_frame_vertically(
        frame,
        (*win).height + (*win).border * 2 as ::core::ffi::c_int - (*frame).height,
    );
}
unsafe extern "C" fn resize_frame(
    mut frame: *mut rp_frame,
    mut pusher: *mut rp_frame,
    mut diff: ::core::ffi::c_int,
    mut c1: Option<unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int>,
    mut c2: Option<unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int>,
    mut c3: Option<unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int>,
    mut c4: Option<unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int>,
    mut resize1: Option<unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()>,
    mut resize2: Option<unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()>,
    mut resize3: Option<
        unsafe extern "C" fn(
            *mut rp_frame,
            *mut rp_frame,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
) -> ::core::ffi::c_int {
    let mut s: *mut rp_screen = frames_screen(frame);
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        if !(cur == frame || cur == pusher) {
            if Some(c1.expect("non-null function pointer")).expect("non-null function pointer")(cur)
                == Some(c3.expect("non-null function pointer")).expect("non-null function pointer")(
                    frame,
                )
            {
                if diff > 0 as ::core::ffi::c_int
                    && abs(Some(c3.expect("non-null function pointer"))
                        .expect("non-null function pointer")(cur)
                        - Some(c1.expect("non-null function pointer"))
                            .expect("non-null function pointer")(cur))
                        - diff
                        <= defaults.window_border_width * 2 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if Some(c2.expect("non-null function pointer")).expect("non-null function pointer")(
                    cur,
                ) >= Some(c2.expect("non-null function pointer"))
                    .expect("non-null function pointer")(frame)
                    && Some(c4.expect("non-null function pointer"))
                        .expect("non-null function pointer")(cur)
                        <= Some(c4.expect("non-null function pointer"))
                            .expect("non-null function pointer")(frame)
                {
                    Some(resize2.expect("non-null function pointer"))
                        .expect("non-null function pointer")(cur, -diff);
                    maximize_all_windows_in_frame(cur);
                } else if Some(c2.expect("non-null function pointer"))
                    .expect("non-null function pointer")(cur)
                    < Some(c2.expect("non-null function pointer"))
                        .expect("non-null function pointer")(frame)
                    && Some(c4.expect("non-null function pointer"))
                        .expect("non-null function pointer")(cur)
                        > Some(c4.expect("non-null function pointer"))
                            .expect("non-null function pointer")(frame)
                    || Some(c2.expect("non-null function pointer"))
                        .expect("non-null function pointer")(cur)
                        >= Some(c2.expect("non-null function pointer"))
                            .expect("non-null function pointer")(frame)
                        && Some(c2.expect("non-null function pointer"))
                            .expect("non-null function pointer")(cur)
                            < Some(c4.expect("non-null function pointer"))
                                .expect("non-null function pointer")(
                                frame
                            )
                    || Some(c4.expect("non-null function pointer"))
                        .expect("non-null function pointer")(cur)
                        > Some(c2.expect("non-null function pointer"))
                            .expect("non-null function pointer")(frame)
                        && Some(c4.expect("non-null function pointer"))
                            .expect("non-null function pointer")(cur)
                            <= Some(c4.expect("non-null function pointer"))
                                .expect("non-null function pointer")(
                                frame
                            )
                {
                    if resize3.expect("non-null function pointer")(cur, frame, -diff)
                        == -(1 as ::core::ffi::c_int)
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    Some(resize1.expect("non-null function pointer")).expect("non-null function pointer")(
        frame, diff,
    );
    maximize_all_windows_in_frame(frame);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn resize_frame_right(
    mut frame: *mut rp_frame,
    mut pusher: *mut rp_frame,
    mut diff: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return resize_frame(
        frame,
        pusher,
        diff,
        Some(frame_left as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_top as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_right as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_bottom as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_resize_right as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(frame_resize_left as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(
            resize_frame_left
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
    );
}
unsafe extern "C" fn resize_frame_left(
    mut frame: *mut rp_frame,
    mut pusher: *mut rp_frame,
    mut diff: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return resize_frame(
        frame,
        pusher,
        diff,
        Some(frame_right as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_top as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_left as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_bottom as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_resize_left as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(frame_resize_right as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(
            resize_frame_right
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
    );
}
unsafe extern "C" fn resize_frame_top(
    mut frame: *mut rp_frame,
    mut pusher: *mut rp_frame,
    mut diff: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return resize_frame(
        frame,
        pusher,
        diff,
        Some(frame_bottom as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_left as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_top as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_right as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_resize_up as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(frame_resize_down as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(
            resize_frame_bottom
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
    );
}
unsafe extern "C" fn resize_frame_bottom(
    mut frame: *mut rp_frame,
    mut pusher: *mut rp_frame,
    mut diff: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return resize_frame(
        frame,
        pusher,
        diff,
        Some(frame_top as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_left as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_bottom as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_right as unsafe extern "C" fn(*mut rp_frame) -> ::core::ffi::c_int),
        Some(frame_resize_down as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(frame_resize_up as unsafe extern "C" fn(*mut rp_frame, ::core::ffi::c_int) -> ()),
        Some(
            resize_frame_top
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn resize_frame_horizontally(
    mut frame: *mut rp_frame,
    mut diff: ::core::ffi::c_int,
) {
    let mut resize_fn: Option<
        unsafe extern "C" fn(
            *mut rp_frame,
            *mut rp_frame,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    > = None;
    let mut l: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut s: *mut rp_screen = frames_screen(frame);
    if num_frames(s) < 2 as ::core::ffi::c_int || diff == 0 as ::core::ffi::c_int {
        return;
    }
    if frame_width(frame) + diff <= defaults.window_border_width * 2 as ::core::ffi::c_int {
        return;
    }
    if frame_right(frame) < screen_right(s) {
        resize_fn = Some(
            resize_frame_right
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
            >;
    } else if frame_left(frame) > screen_left(s) {
        resize_fn = Some(
            resize_frame_left
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
            >;
    } else {
        return;
    }
    l = screen_copy_frameset(s);
    if Some(resize_fn.expect("non-null function pointer")).expect("non-null function pointer")(
        frame,
        ::core::ptr::null_mut::<rp_frame>(),
        diff,
    ) == -(1 as ::core::ffi::c_int)
    {
        screen_restore_frameset(s, l);
    } else {
        frameset_free(l);
    }
    free(l as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn resize_frame_vertically(
    mut frame: *mut rp_frame,
    mut diff: ::core::ffi::c_int,
) {
    let mut resize_fn: Option<
        unsafe extern "C" fn(
            *mut rp_frame,
            *mut rp_frame,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    > = None;
    let mut l: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut s: *mut rp_screen = frames_screen(frame);
    if num_frames(s) < 2 as ::core::ffi::c_int || diff == 0 as ::core::ffi::c_int {
        return;
    }
    if frame_height(frame) + diff <= defaults.window_border_width * 2 as ::core::ffi::c_int {
        return;
    }
    if frame_bottom(frame) < screen_bottom(s) {
        resize_fn = Some(
            resize_frame_bottom
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
            >;
    } else if frame_top(frame) > screen_top(s) {
        resize_fn = Some(
            resize_frame_top
                as unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
        )
            as Option<
                unsafe extern "C" fn(
                    *mut rp_frame,
                    *mut rp_frame,
                    ::core::ffi::c_int,
                ) -> ::core::ffi::c_int,
            >;
    } else {
        return;
    }
    l = screen_copy_frameset(s);
    if Some(resize_fn.expect("non-null function pointer")).expect("non-null function pointer")(
        frame,
        ::core::ptr::null_mut::<rp_frame>(),
        diff,
    ) == -(1 as ::core::ffi::c_int)
    {
        screen_restore_frameset(s, l);
    } else {
        frameset_free(l);
    }
    free(l as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn frame_is_below(
    mut src: *mut rp_frame,
    mut frame: *mut rp_frame,
) -> ::core::ffi::c_int {
    if (*frame).y > (*src).y {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn frame_is_above(
    mut src: *mut rp_frame,
    mut frame: *mut rp_frame,
) -> ::core::ffi::c_int {
    if (*frame).y < (*src).y {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn frame_is_left(
    mut src: *mut rp_frame,
    mut frame: *mut rp_frame,
) -> ::core::ffi::c_int {
    if (*frame).x < (*src).x {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn frame_is_right(
    mut src: *mut rp_frame,
    mut frame: *mut rp_frame,
) -> ::core::ffi::c_int {
    if (*frame).x > (*src).x {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn total_frame_area(mut s: *mut rp_screen) -> ::core::ffi::c_int {
    let mut area: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        area += (*cur).width * (*cur).height;
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    return area;
}
unsafe extern "C" fn frames_overlap(
    mut f1: *mut rp_frame,
    mut f2: *mut rp_frame,
) -> ::core::ffi::c_int {
    if (*f1).x >= (*f2).x + (*f2).width
        || (*f1).y >= (*f2).y + (*f2).height
        || (*f2).x >= (*f1).x + (*f1).width
        || (*f2).y >= (*f1).y + (*f1).height
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn frame_overlaps(mut frame: *mut rp_frame) -> ::core::ffi::c_int {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    s = frames_screen(frame);
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        if cur != frame && frames_overlap(cur, frame) != 0 {
            return 1 as ::core::ffi::c_int;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn remove_frame(mut frame: *mut rp_frame) {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut area: ::core::ffi::c_int = 0;
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if frame.is_null() {
        return;
    }
    s = frames_screen(frame);
    area = total_frame_area(s);
    list_del(&raw mut (*frame).node);
    win = find_window_number((*frame).win_number);
    hide_window(win);
    hide_others(win);
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        let mut tmp_frame: rp_frame = rp_frame {
            number: 0,
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            win_number: 0,
            last_access: 0,
            dedicated: 0,
            node: list_head {
                next: ::core::ptr::null::<list_head>() as *mut list_head,
                prev: ::core::ptr::null::<list_head>() as *mut list_head,
            },
        };
        let mut fits: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        memcpy(
            &raw mut tmp_frame as *mut ::core::ffi::c_void,
            cur as *const ::core::ffi::c_void,
            ::core::mem::size_of::<rp_frame>() as size_t,
        );
        if frame_is_below(frame, cur) != 0 || frame_is_above(frame, cur) != 0 {
            if frame_is_below(frame, cur) != 0 {
                (*cur).y = (*frame).y;
            }
            (*cur).height += (*frame).height;
        }
        if total_frame_area(s) > area || frames_overlap(cur, frame) == 0 || frame_overlaps(cur) != 0
        {
            memcpy(
                cur as *mut ::core::ffi::c_void,
                &raw mut tmp_frame as *const ::core::ffi::c_void,
                ::core::mem::size_of::<rp_frame>() as size_t,
            );
        } else {
            memcpy(
                &raw mut tmp_frame as *mut ::core::ffi::c_void,
                cur as *const ::core::ffi::c_void,
                ::core::mem::size_of::<rp_frame>() as size_t,
            );
            fits = 1 as ::core::ffi::c_int;
        }
        if frame_is_left(frame, cur) != 0 || frame_is_right(frame, cur) != 0 {
            if frame_is_right(frame, cur) != 0 {
                (*cur).x = (*frame).x;
            }
            (*cur).width += (*frame).width;
        }
        if total_frame_area(s) > area || frames_overlap(cur, frame) == 0 || frame_overlaps(cur) != 0
        {
            memcpy(
                cur as *mut ::core::ffi::c_void,
                &raw mut tmp_frame as *const ::core::ffi::c_void,
                ::core::mem::size_of::<rp_frame>() as size_t,
            );
        } else {
            fits = 1 as ::core::ffi::c_int;
        }
        if fits != 0 {
            if (*cur).win_number != EMPTY {
                let mut new: *mut rp_window = find_window_number((*cur).win_number);
                maximize_all_windows_in_frame(cur);
                XRaiseWindow(dpy, (*new).w);
            }
        } else {
            memcpy(
                cur as *mut ::core::ffi::c_void,
                &raw mut tmp_frame as *const ::core::ffi::c_void,
                ::core::mem::size_of::<rp_frame>() as size_t,
            );
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    frame_free(s, frame);
}
#[no_mangle]
pub unsafe extern "C" fn set_active_frame(
    mut frame: *mut rp_frame,
    mut force_indicator: ::core::ffi::c_int,
) {
    let mut old_s: *mut rp_screen = rp_current_screen;
    let mut s: *mut rp_screen = frames_screen(frame);
    let mut old: ::core::ffi::c_int = (*rp_current_screen).current_frame;
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut old_win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut old_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    win = find_window_number((*frame).win_number);
    old_frame = current_frame();
    if !old_frame.is_null() {
        old_win = find_window_number((*old_frame).win_number);
    } else {
        old_win = ::core::ptr::null_mut::<rp_window>();
    }
    give_window_focus(win, old_win);
    update_last_access(frame);
    (*s).current_frame = (*frame).number;
    rp_current_screen = s;
    update_bar(s);
    if old != (*s).current_frame && num_frames(s) > 1 as ::core::ffi::c_int || s != old_s {
        show_frame_indicator(force_indicator);
        hook_run(&raw mut rp_switch_frame_hook);
    }
    if (*frame).win_number == EMPTY {
        set_window_focus((*s).key_window);
    }
    if s != old_s {
        hook_run(&raw mut rp_switch_screen_hook);
    }
}
#[no_mangle]
pub unsafe extern "C" fn exchange_with_frame(mut cur: *mut rp_frame, mut frame: *mut rp_frame) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut last_win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if frame.is_null() || frame == cur {
        return;
    }
    win = find_window_number((*cur).win_number);
    last_win = set_frames_window(frame, win);
    set_frames_window(cur, last_win);
    if !last_win.is_null() {
        maximize(last_win);
    }
    if !win.is_null() {
        maximize(win);
        update_window_names((*win).scr, defaults.window_fmt);
    }
    update_last_access(frame);
    set_active_frame(frame, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn blank_frame(mut frame: *mut rp_frame) {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if (*frame).win_number == EMPTY {
        return;
    }
    s = frames_screen(frame);
    win = find_window_number((*frame).win_number);
    hide_window(win);
    hide_others(win);
    set_frames_window(frame, ::core::ptr::null_mut::<rp_window>());
    update_bar(s);
    set_window_focus((*frames_screen(frame)).key_window);
}
#[no_mangle]
pub unsafe extern "C" fn hide_frame_indicator() {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        XUnmapWindow(dpy, (*cur).frame_window);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
}
#[no_mangle]
pub unsafe extern "C" fn show_frame_indicator(mut force: ::core::ffi::c_int) {
    if num_frames(rp_current_screen) > 1 as ::core::ffi::c_int || force != 0 {
        hide_frame_indicator();
        if defaults.frame_indicator_timeout != -(1 as ::core::ffi::c_int) {
            show_frame_message(defaults.frame_fmt);
            alarm(defaults.frame_indicator_timeout as ::core::ffi::c_uint);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn show_frame_message(mut msg: *mut ::core::ffi::c_char) {
    let mut s: *mut rp_screen = rp_current_screen;
    let mut width: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int = 0;
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut elem: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut msgbuf: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    frame = current_frame();
    win = current_window();
    if !win.is_null() {
        let mut g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
        g = groups_find_group_by_window(win);
        elem = group_find_window(&raw mut (*g).mapped_windows, win);
    }
    msgbuf = sbuf_new(0 as size_t);
    if !elem.is_null() {
        format_string(msg, elem, msgbuf);
    } else {
        sbuf_concat(msgbuf, EMPTY_FRAME_MESSAGE.as_ptr());
    }
    width = defaults.bar_x_padding * 2 as ::core::ffi::c_int
        + rp_text_width(s, (*msgbuf).data, (*msgbuf).len as ::core::ffi::c_int);
    height = (*(*s).xft_font).ascent
        + (*(*s).xft_font).descent
        + defaults.bar_y_padding * 2 as ::core::ffi::c_int;
    hide_frame_indicator();
    XMoveResizeWindow(
        dpy,
        (*s).frame_window,
        (*s).left + (*frame).x + (*frame).width / 2 as ::core::ffi::c_int
            - width / 2 as ::core::ffi::c_int,
        (*s).top + (*frame).y + (*frame).height / 2 as ::core::ffi::c_int
            - height / 2 as ::core::ffi::c_int,
        width as ::core::ffi::c_uint,
        height as ::core::ffi::c_uint,
    );
    XMapRaised(dpy, (*s).frame_window);
    XClearWindow(dpy, (*s).frame_window);
    XSync(dpy, False);
    rp_draw_string(
        s,
        (*s).frame_window as Drawable,
        STYLE_NORMAL,
        defaults.bar_x_padding,
        defaults.bar_y_padding + (*(*s).xft_font).ascent,
        (*msgbuf).data,
        (*msgbuf).len as ::core::ffi::c_int,
    );
    sbuf_free(msgbuf);
}
#[no_mangle]
pub unsafe extern "C" fn find_frame_up(mut frame: *mut rp_frame) -> *mut rp_frame {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    s = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*s).node != &raw mut rp_screens {
        cur = ({
            let mut __mptr: *const list_head = (*s).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur).node != &raw mut (*s).frames {
            if frame_top_abs(frame) == frame_bottom_abs(cur) {
                if frame_right_abs(frame) >= frame_left_abs(cur)
                    && frame_left_abs(frame) <= frame_right_abs(cur)
                {
                    return cur;
                }
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        s = ({
            let mut __mptr: *const list_head = (*s).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
#[no_mangle]
pub unsafe extern "C" fn find_frame_down(mut frame: *mut rp_frame) -> *mut rp_frame {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    s = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*s).node != &raw mut rp_screens {
        cur = ({
            let mut __mptr: *const list_head = (*s).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur).node != &raw mut (*s).frames {
            if frame_bottom_abs(frame) == frame_top_abs(cur) {
                if frame_right_abs(frame) >= frame_left_abs(cur)
                    && frame_left_abs(frame) <= frame_right_abs(cur)
                {
                    return cur;
                }
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        s = ({
            let mut __mptr: *const list_head = (*s).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
#[no_mangle]
pub unsafe extern "C" fn find_frame_left(mut frame: *mut rp_frame) -> *mut rp_frame {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    s = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*s).node != &raw mut rp_screens {
        cur = ({
            let mut __mptr: *const list_head = (*s).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur).node != &raw mut (*s).frames {
            if frame_left_abs(frame) == frame_right_abs(cur) {
                if frame_top_abs(frame) >= frame_top_abs(cur)
                    && frame_top_abs(frame) < frame_bottom_abs(cur)
                {
                    return cur;
                }
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        s = ({
            let mut __mptr: *const list_head = (*s).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
#[no_mangle]
pub unsafe extern "C" fn find_frame_right(mut frame: *mut rp_frame) -> *mut rp_frame {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    s = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*s).node != &raw mut rp_screens {
        cur = ({
            let mut __mptr: *const list_head = (*s).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur).node != &raw mut (*s).frames {
            if frame_right_abs(frame) == frame_left_abs(cur) {
                if frame_top_abs(frame) >= frame_top_abs(cur)
                    && frame_top_abs(frame) < frame_bottom_abs(cur)
                {
                    return cur;
                }
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        s = ({
            let mut __mptr: *const list_head = (*s).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
#[no_mangle]
pub unsafe extern "C" fn find_frame_number(mut num: ::core::ffi::c_int) -> *mut rp_frame {
    let mut cur_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        cur_frame = ({
            let mut __mptr: *const list_head = (*cur_screen).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur_frame).node != &raw mut (*cur_screen).frames {
            if (*cur_frame).number == num {
                return cur_frame;
            }
            cur_frame = ({
                let mut __mptr: *const list_head = (*cur_frame).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
        }
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return ::core::ptr::null_mut::<rp_frame>();
}
