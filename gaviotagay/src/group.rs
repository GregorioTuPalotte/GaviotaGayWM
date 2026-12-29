extern "C" {
    pub type _XGC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn list_size(list: *mut list_head) -> ::core::ffi::c_int;
    fn list_empty(head: *mut list_head) -> ::core::ffi::c_int;
    fn list_move_tail(list: *mut list_head, head: *mut list_head);
    fn list_del(entry: *mut list_head);
    fn list_add_tail(new: *mut list_head, head: *mut list_head);
    fn list_add(new: *mut list_head, head: *mut list_head);
    fn numset_new() -> *mut numset;
    fn numset_free(ns: *mut numset);
    fn numset_release(ns: *mut numset, n: ::core::ffi::c_int);
    fn numset_request(ns: *mut numset) -> ::core::ffi::c_int;
    static mut rp_groups: list_head;
    static mut rp_have_xrandr: ::core::ffi::c_int;
    static mut rp_current_group: *mut rp_group;
    static mut rp_current_screen: *mut rp_screen;
    static mut rp_switch_group_hook: list_head;
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_clear(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn find_windows_frame(win: *mut rp_window) -> *mut rp_frame;
    fn current_window() -> *mut rp_window;
    fn hook_run(hook: *mut list_head);
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn xsprintf(fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn str_comp(
        s1: *mut ::core::ffi::c_char,
        s2: *mut ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type XID = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type GC = *mut _XGC;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const DEFAULT_GROUP_NAME: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"default\0") };
pub const GROUP_DELETE_GROUP_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const GROUP_DELETE_GROUP_NONEMPTY: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GROUP_DELETE_LAST_GROUP: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
static mut group_numset: *mut numset = ::core::ptr::null::<numset>() as *mut numset;
unsafe extern "C" fn set_current_group_1(mut g: *mut rp_group) {
    static mut counter: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    rp_current_group = g;
    if !g.is_null() {
        let fresh0 = counter;
        counter = counter + 1;
        (*g).last_access = fresh0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_groups() {
    let mut g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    group_numset = numset_new();
    rp_groups.next = &raw mut rp_groups;
    rp_groups.prev = &raw mut rp_groups;
    g = group_new(
        numset_request(group_numset),
        DEFAULT_GROUP_NAME.as_ptr() as *mut ::core::ffi::c_char,
    );
    set_current_group_1(g);
    list_add_tail(&raw mut (*g).node, &raw mut rp_groups);
}
#[no_mangle]
pub unsafe extern "C" fn free_groups() {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = rp_groups.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    tmp = (*iter).next;
    while iter != &raw mut rp_groups {
        group_free(cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
        tmp = (*iter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn group_get_numset() -> *mut numset {
    return group_numset;
}
#[no_mangle]
pub unsafe extern "C" fn get_group_list(
    mut delim: *mut ::core::ffi::c_char,
    mut buffer: *mut sbuf,
    mut mark_start: *mut ::core::ffi::c_int,
    mut mark_end: *mut ::core::ffi::c_int,
) {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut last: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    if buffer.is_null() {
        return;
    }
    sbuf_clear(buffer);
    last = group_last_group();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        let mut fmt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut separator: ::core::ffi::c_char = 0;
        if cur == rp_current_group {
            *mark_start = strlen(sbuf_get(buffer)) as ::core::ffi::c_int;
        }
        if cur == rp_current_group {
            separator = '*' as i32 as ::core::ffi::c_char;
        } else if cur == last {
            separator = '+' as i32 as ::core::ffi::c_char;
        } else {
            separator = '-' as i32 as ::core::ffi::c_char;
        }
        if delim.is_null() {
            sbuf_concat(buffer, b" \0" as *const u8 as *const ::core::ffi::c_char);
        }
        fmt = xsprintf(
            b"%d%c%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*cur).number,
            separator as ::core::ffi::c_int,
            (*cur).name,
        );
        sbuf_concat(buffer, fmt);
        free(fmt as *mut ::core::ffi::c_void);
        if delim.is_null() {
            sbuf_concat(buffer, b" \0" as *const u8 as *const ::core::ffi::c_char);
        }
        if !delim.is_null() && (*cur).node.next != &raw mut rp_groups {
            sbuf_concat(buffer, delim);
        }
        if cur == rp_current_group {
            *mark_end = strlen(sbuf_get(buffer)) as ::core::ffi::c_int;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
}
#[no_mangle]
pub unsafe extern "C" fn group_new(
    mut number: ::core::ffi::c_int,
    mut name: *mut ::core::ffi::c_char,
) -> *mut rp_group {
    let mut g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    g = xmalloc(::core::mem::size_of::<rp_group>() as size_t) as *mut rp_group;
    if !name.is_null() {
        (*g).name = xstrdup(name);
    } else {
        (*g).name = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*g).last_access = 0 as ::core::ffi::c_int;
    (*g).number = number;
    (*g).numset = numset_new();
    (*g).unmapped_windows.next = &raw mut (*g).unmapped_windows;
    (*g).unmapped_windows.prev = &raw mut (*g).unmapped_windows;
    (*g).mapped_windows.next = &raw mut (*g).mapped_windows;
    (*g).mapped_windows.prev = &raw mut (*g).mapped_windows;
    return g;
}
#[no_mangle]
pub unsafe extern "C" fn group_free(mut g: *mut rp_group) {
    free((*g).name as *mut ::core::ffi::c_void);
    numset_free((*g).numset);
    numset_release(group_numset, (*g).number);
    free(g as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn group_add_new_group(mut name: *mut ::core::ffi::c_char) -> *mut rp_group {
    let mut g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    g = group_new(numset_request(group_numset), name);
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        if (*cur).number > (*g).number {
            list_add_tail(&raw mut (*g).node, &raw mut (*cur).node);
            return g;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
    list_add_tail(&raw mut (*g).node, &raw mut rp_groups);
    return g;
}
#[no_mangle]
pub unsafe extern "C" fn group_resort_group(mut g: *mut rp_group) {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut last: *mut list_head = &raw mut rp_groups;
    list_del(&raw mut (*g).node);
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        if (*cur).number > (*g).number {
            list_add(&raw mut (*g).node, last);
            return;
        }
        last = &raw mut (*cur).node;
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
    list_add(&raw mut (*g).node, last);
}
#[no_mangle]
pub unsafe extern "C" fn group_rename(mut g: *mut rp_group, mut name: *mut ::core::ffi::c_char) {
    free((*g).name as *mut ::core::ffi::c_void);
    (*g).name = xstrdup(name);
}
#[no_mangle]
pub unsafe extern "C" fn group_next_group() -> *mut rp_group {
    return ({
        let mut ret: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
        let mut a_head: *mut list_head = &raw mut rp_groups;
        if (*rp_current_group).node.next == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_group
            }) as *mut rp_group;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*rp_current_group).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_group
            }) as *mut rp_group;
        }
        ret
    });
}
#[no_mangle]
pub unsafe extern "C" fn group_prev_group() -> *mut rp_group {
    return ({
        let mut ret: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
        let mut a_head: *mut list_head = &raw mut rp_groups;
        if (*rp_current_group).node.prev == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_group
            }) as *mut rp_group;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*rp_current_group).node.prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_group
            }) as *mut rp_group;
        }
        ret
    });
}
#[no_mangle]
pub unsafe extern "C" fn group_last_group() -> *mut rp_group {
    let mut last_access: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut most_recent: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        if cur != rp_current_group && (*cur).last_access > last_access {
            most_recent = cur;
            last_access = (*cur).last_access;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
    return most_recent;
}
#[no_mangle]
pub unsafe extern "C" fn groups_find_group_by_name(
    mut s: *mut ::core::ffi::c_char,
    mut exact_match: ::core::ffi::c_int,
) -> *mut rp_group {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    if exact_match == 0 {
        cur = ({
            let mut __mptr: *const list_head = rp_groups.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
        while &raw mut (*cur).node != &raw mut rp_groups {
            if !(*cur).name.is_null() && str_comp(s, (*cur).name, strlen(s)) != 0 {
                return cur;
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_group
            }) as *mut rp_group;
        }
    } else {
        cur = ({
            let mut __mptr: *const list_head = rp_groups.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
        while &raw mut (*cur).node != &raw mut rp_groups {
            if !(*cur).name.is_null() && strcmp((*cur).name, s) == 0 {
                return cur;
            }
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_group
            }) as *mut rp_group;
        }
    }
    return ::core::ptr::null_mut::<rp_group>();
}
#[no_mangle]
pub unsafe extern "C" fn groups_find_group_by_number(mut n: ::core::ffi::c_int) -> *mut rp_group {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        if (*cur).number == n {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
    return ::core::ptr::null_mut::<rp_group>();
}
#[no_mangle]
pub unsafe extern "C" fn groups_find_group_by_window(mut win: *mut rp_window) -> *mut rp_group {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut elem: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        elem = group_find_window(&raw mut (*cur).mapped_windows, win);
        if !elem.is_null() {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
    return ::core::ptr::null_mut::<rp_group>();
}
#[no_mangle]
pub unsafe extern "C" fn groups_find_group_by_group(mut g: *mut rp_group) -> *mut rp_group {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        if cur == g {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
    return ::core::ptr::null_mut::<rp_group>();
}
#[no_mangle]
pub unsafe extern "C" fn group_find_window(
    mut list: *mut list_head,
    mut win: *mut rp_window,
) -> *mut rp_window_elem {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = (*list).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != list {
        if (*cur).win == win {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
    }
    return ::core::ptr::null_mut::<rp_window_elem>();
}
#[no_mangle]
pub unsafe extern "C" fn group_find_window_by_number(
    mut g: *mut rp_group,
    mut num: ::core::ffi::c_int,
) -> *mut rp_window_elem {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = (*g).mapped_windows.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != &raw mut (*g).mapped_windows {
        if (*cur).number == num {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
    }
    return ::core::ptr::null_mut::<rp_window_elem>();
}
unsafe extern "C" fn group_insert_window(mut h: *mut list_head, mut w: *mut rp_window_elem) {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = (*h).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != h {
        if (*cur).number > (*w).number {
            list_add_tail(&raw mut (*w).node, &raw mut (*cur).node);
            return;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
    }
    list_add_tail(&raw mut (*w).node, h);
}
unsafe extern "C" fn group_in_list(
    mut h: *mut list_head,
    mut w: *mut rp_window_elem,
) -> ::core::ffi::c_int {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = (*h).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != h {
        if cur == w {
            return 1 as ::core::ffi::c_int;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn group_resort_window(mut g: *mut rp_group, mut w: *mut rp_window_elem) {
    if group_in_list(&raw mut (*g).mapped_windows, w) == 0 {
        return;
    }
    list_del(&raw mut (*w).node);
    group_insert_window(&raw mut (*g).mapped_windows, w);
}
#[no_mangle]
pub unsafe extern "C" fn group_add_window(mut g: *mut rp_group, mut w: *mut rp_window) {
    let mut we: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    we = xmalloc(::core::mem::size_of::<rp_window_elem>() as size_t) as *mut rp_window_elem;
    (*we).win = w;
    (*we).number = -(1 as ::core::ffi::c_int);
    list_add_tail(&raw mut (*we).node, &raw mut (*g).unmapped_windows);
}
#[no_mangle]
pub unsafe extern "C" fn group_map_window(mut g: *mut rp_group, mut win: *mut rp_window) {
    let mut we: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    we = group_find_window(&raw mut (*g).unmapped_windows, win);
    if !we.is_null() {
        (*we).number = numset_request((*g).numset);
        list_del(&raw mut (*we).node);
        group_insert_window(&raw mut (*g).mapped_windows, we);
    }
}
#[no_mangle]
pub unsafe extern "C" fn groups_map_window(mut win: *mut rp_window) {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        group_map_window(cur, win);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
}
#[no_mangle]
pub unsafe extern "C" fn group_unmap_window(mut g: *mut rp_group, mut win: *mut rp_window) {
    let mut we: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    we = group_find_window(&raw mut (*g).mapped_windows, win);
    if !we.is_null() {
        numset_release((*g).numset, (*we).number);
        list_move_tail(&raw mut (*we).node, &raw mut (*g).unmapped_windows);
    }
}
#[no_mangle]
pub unsafe extern "C" fn groups_unmap_window(mut win: *mut rp_window) {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        group_unmap_window(cur, win);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
}
#[no_mangle]
pub unsafe extern "C" fn group_del_window(mut g: *mut rp_group, mut win: *mut rp_window) {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = (*g).unmapped_windows.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    tmp = (*iter).next;
    while iter != &raw mut (*g).unmapped_windows {
        if (*cur).win == win {
            list_del(&raw mut (*cur).node);
            free(cur as *mut ::core::ffi::c_void);
        }
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
        tmp = (*iter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn groups_del_window(mut win: *mut rp_window) {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        group_del_window(cur, win);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
}
#[no_mangle]
pub unsafe extern "C" fn group_last_window(
    mut g: *mut rp_group,
    mut s: *mut rp_screen,
) -> *mut rp_window {
    let mut last_access: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut most_recent: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = (*g).mapped_windows.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != &raw mut (*g).mapped_windows {
        if (*(*cur).win).last_access >= last_access
            && (*cur).win != current_window()
            && find_windows_frame((*cur).win).is_null()
            && ((*(*cur).win).scr == s || rp_have_xrandr != 0)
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
#[no_mangle]
pub unsafe extern "C" fn group_next_window(
    mut g: *mut rp_group,
    mut win: *mut rp_window,
) -> *mut rp_window {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut we: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    if win.is_null() {
        return group_last_window(g, rp_current_screen);
    }
    we = group_find_window(&raw mut (*g).mapped_windows, win);
    if we.is_null() {
        return group_last_window(g, (*win).scr);
    }
    cur = ({
        let mut ret: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
        let mut a_head: *mut list_head = &raw mut (*g).mapped_windows;
        if (*we).node.next == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window_elem
            }) as *mut rp_window_elem;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*we).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window_elem
            }) as *mut rp_window_elem;
        }
        ret
    }) as *mut rp_window_elem;
    while cur != we {
        if find_windows_frame((*cur).win).is_null()
            && ((*(*cur).win).scr == (*win).scr || rp_have_xrandr != 0)
        {
            return (*cur).win;
        }
        cur = ({
            let mut ret: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
            let mut a_head: *mut list_head = &raw mut (*g).mapped_windows;
            if (*cur).node.next == a_head {
                ret = ({
                    let mut __mptr: *const list_head = (*a_head).next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(16 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window_elem
                }) as *mut rp_window_elem;
            } else {
                ret = ({
                    let mut __mptr: *const list_head = (*cur).node.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(16 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window_elem
                }) as *mut rp_window_elem;
            }
            ret
        }) as *mut rp_window_elem;
    }
    return ::core::ptr::null_mut::<rp_window>();
}
#[no_mangle]
pub unsafe extern "C" fn group_prev_window(
    mut g: *mut rp_group,
    mut win: *mut rp_window,
) -> *mut rp_window {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut we: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    if win.is_null() {
        return group_last_window(g, rp_current_screen);
    }
    we = group_find_window(&raw mut (*g).mapped_windows, win);
    if we.is_null() {
        return group_last_window(g, (*win).scr);
    }
    cur = ({
        let mut ret: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
        let mut a_head: *mut list_head = &raw mut (*g).mapped_windows;
        if (*we).node.prev == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window_elem
            }) as *mut rp_window_elem;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*we).node.prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                    as *mut rp_window_elem
            }) as *mut rp_window_elem;
        }
        ret
    }) as *mut rp_window_elem;
    while cur != we {
        if find_windows_frame((*cur).win).is_null()
            && ((*(*cur).win).scr == (*win).scr || rp_have_xrandr != 0)
        {
            return (*cur).win;
        }
        cur = ({
            let mut ret: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
            let mut a_head: *mut list_head = &raw mut (*g).mapped_windows;
            if (*cur).node.prev == a_head {
                ret = ({
                    let mut __mptr: *const list_head = (*a_head).prev;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(16 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window_elem
                }) as *mut rp_window_elem;
            } else {
                ret = ({
                    let mut __mptr: *const list_head = (*cur).node.prev;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(16 as ::core::ffi::c_ulong as isize))
                        as *mut rp_window_elem
                }) as *mut rp_window_elem;
            }
            ret
        }) as *mut rp_window_elem;
    }
    return ::core::ptr::null_mut::<rp_window>();
}
#[no_mangle]
pub unsafe extern "C" fn group_move_window(mut to: *mut rp_group, mut win: *mut rp_window) {
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut from: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut we: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        we = group_find_window(&raw mut (*cur).mapped_windows, win);
        if !we.is_null() {
            from = cur;
            break;
        } else {
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                    as *mut rp_group
            }) as *mut rp_group;
        }
    }
    if we.is_null() || from.is_null() {
        return;
    }
    numset_release((*from).numset, (*we).number);
    list_del(&raw mut (*we).node);
    (*we).number = numset_request((*to).numset);
    group_insert_window(&raw mut (*to).mapped_windows, we);
}
#[no_mangle]
pub unsafe extern "C" fn groups_merge(mut from: *mut rp_group, mut to: *mut rp_group) {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    if from == to {
        return;
    }
    iter = (*from).unmapped_windows.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    tmp = (*iter).next;
    while iter != &raw mut (*from).unmapped_windows {
        list_del(&raw mut (*cur).node);
        list_add_tail(&raw mut (*cur).node, &raw mut (*to).unmapped_windows);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
        tmp = (*iter).next;
    }
    iter = (*from).mapped_windows.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    tmp = (*iter).next;
    while iter != &raw mut (*from).mapped_windows {
        numset_release((*from).numset, (*cur).number);
        list_del(&raw mut (*cur).node);
        (*cur).number = numset_request((*to).numset);
        group_insert_window(&raw mut (*to).mapped_windows, cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
        tmp = (*iter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_current_group(mut g: *mut rp_group) {
    if rp_current_group == g || g.is_null() {
        return;
    }
    set_current_group_1(g);
    hook_run(&raw mut rp_switch_group_hook);
}
#[no_mangle]
pub unsafe extern "C" fn group_delete_group(mut g: *mut rp_group) -> ::core::ffi::c_int {
    if list_empty(&raw mut (*g).mapped_windows) != 0
        && list_empty(&raw mut (*g).unmapped_windows) != 0
    {
        if list_size(&raw mut rp_groups) == 1 as ::core::ffi::c_int {
            return GROUP_DELETE_LAST_GROUP;
        }
        if g == rp_current_group {
            let mut next: *mut rp_group = group_last_group();
            set_current_group(if !next.is_null() {
                next
            } else {
                group_next_group()
            });
        }
        list_del(&raw mut (*g).node);
        group_free(g);
        return GROUP_DELETE_GROUP_OK;
    } else {
        return GROUP_DELETE_GROUP_NONEMPTY;
    };
}
#[no_mangle]
pub unsafe extern "C" fn group_last_window_by_class(
    mut g: *mut rp_group,
    mut class: *mut ::core::ffi::c_char,
) -> *mut rp_window {
    let mut last_access: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut most_recent: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut s: *mut rp_screen = rp_current_screen;
    cur = ({
        let mut __mptr: *const list_head = (*g).mapped_windows.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != &raw mut (*g).mapped_windows {
        if (*(*cur).win).last_access >= last_access
            && (*cur).win != current_window()
            && find_windows_frame((*cur).win).is_null()
            && ((*(*cur).win).scr == s || rp_have_xrandr != 0)
            && strcmp(class, (*(*cur).win).res_class) != 0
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
#[no_mangle]
pub unsafe extern "C" fn group_last_window_by_class_complement(
    mut g: *mut rp_group,
    mut class: *mut ::core::ffi::c_char,
) -> *mut rp_window {
    let mut last_access: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut most_recent: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut s: *mut rp_screen = rp_current_screen;
    cur = ({
        let mut __mptr: *const list_head = (*g).mapped_windows.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != &raw mut (*g).mapped_windows {
        if (*(*cur).win).last_access >= last_access
            && (*cur).win != current_window()
            && find_windows_frame((*cur).win).is_null()
            && ((*(*cur).win).scr == s || rp_have_xrandr != 0)
            && strcmp(class, (*(*cur).win).res_class) == 0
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
