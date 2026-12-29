extern "C" {
    pub type _XOC;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    static mut defaults: rp_defaults;
    fn set_selection(txt: *mut ::core::ffi::c_char);
    fn set_nselection(txt: *mut ::core::ffi::c_char, len: ::core::ffi::c_int);
    fn get_selection() -> *mut ::core::ffi::c_char;
    fn marked_message_printf(
        mark_start: ::core::ffi::c_int,
        mark_end: ::core::ffi::c_int,
        fmt: *mut ::core::ffi::c_char,
        ...
    );
    fn history_add(_: ::core::ffi::c_int, item: *const ::core::ffi::c_char);
    fn history_next(_: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn history_previous(_: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn history_expand_line(
        _: ::core::ffi::c_int,
        string: *mut ::core::ffi::c_char,
        output: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn completions_complete(
        c: *mut rp_completions,
        partial: *mut ::core::ffi::c_char,
        direction: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn completions_new(list_fn: completion_fn, style: completion_styles) -> *mut rp_completions;
    fn completions_free(c: *mut rp_completions);
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xrealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
}
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
pub type size_t = usize;
pub type XID = ::core::ffi::c_ulong;
pub type Atom = ::core::ffi::c_ulong;
pub type KeySym = XID;
pub type XFontSet = *mut _XOC;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct list_head {
    pub next: *mut list_head,
    pub prev: *mut list_head,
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
pub type edit_status = ::core::ffi::c_uint;
pub const EDIT_NO_OP: edit_status = 6;
pub const EDIT_DONE: edit_status = 5;
pub const EDIT_ABORT: edit_status = 4;
pub const EDIT_COMPLETE: edit_status = 3;
pub const EDIT_MOVE: edit_status = 2;
pub const EDIT_DELETE: edit_status = 1;
pub const EDIT_INSERT: edit_status = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct edit_binding {
    pub key: rp_key,
    pub func: Option<unsafe extern "C" fn(*mut rp_input_line) -> edit_status>,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const XK_BackSpace: ::core::ffi::c_int = 0xff08 as ::core::ffi::c_int;
pub const XK_Tab: ::core::ffi::c_int = 0xff09 as ::core::ffi::c_int;
pub const XK_Return: ::core::ffi::c_int = 0xff0d as ::core::ffi::c_int;
pub const XK_Escape: ::core::ffi::c_int = 0xff1b as ::core::ffi::c_int;
pub const XK_Delete: ::core::ffi::c_int = 0xffff as ::core::ffi::c_int;
pub const XK_Home: ::core::ffi::c_int = 0xff50 as ::core::ffi::c_int;
pub const XK_Left: ::core::ffi::c_int = 0xff51 as ::core::ffi::c_int;
pub const XK_Up: ::core::ffi::c_int = 0xff52 as ::core::ffi::c_int;
pub const XK_Right: ::core::ffi::c_int = 0xff53 as ::core::ffi::c_int;
pub const XK_Down: ::core::ffi::c_int = 0xff54 as ::core::ffi::c_int;
pub const XK_End: ::core::ffi::c_int = 0xff57 as ::core::ffi::c_int;
pub const XK_KP_Enter: ::core::ffi::c_int = 0xff8d as ::core::ffi::c_int;
pub const XK_ISO_Left_Tab: ::core::ffi::c_int = 0xfe20 as ::core::ffi::c_int;
pub const XK_a: ::core::ffi::c_int = 0x61 as ::core::ffi::c_int;
pub const XK_b: ::core::ffi::c_int = 0x62 as ::core::ffi::c_int;
pub const XK_d: ::core::ffi::c_int = 0x64 as ::core::ffi::c_int;
pub const XK_e: ::core::ffi::c_int = 0x65 as ::core::ffi::c_int;
pub const XK_f: ::core::ffi::c_int = 0x66 as ::core::ffi::c_int;
pub const XK_g: ::core::ffi::c_int = 0x67 as ::core::ffi::c_int;
pub const XK_h: ::core::ffi::c_int = 0x68 as ::core::ffi::c_int;
pub const XK_k: ::core::ffi::c_int = 0x6b as ::core::ffi::c_int;
pub const XK_m: ::core::ffi::c_int = 0x6d as ::core::ffi::c_int;
pub const XK_n: ::core::ffi::c_int = 0x6e as ::core::ffi::c_int;
pub const XK_p: ::core::ffi::c_int = 0x70 as ::core::ffi::c_int;
pub const XK_u: ::core::ffi::c_int = 0x75 as ::core::ffi::c_int;
pub const XK_y: ::core::ffi::c_int = 0x79 as ::core::ffi::c_int;
pub const RP_CONTROL_MASK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const RP_META_MASK: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const COMPLETION_NEXT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const COMPLETION_PREVIOUS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut saved_command: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
static mut edit_bindings: [edit_binding; 31] = unsafe {
    [
        edit_binding {
            key: rp_key {
                sym: XK_g as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(editor_abort as unsafe extern "C" fn(*mut rp_input_line) -> edit_status),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Escape as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(editor_abort as unsafe extern "C" fn(*mut rp_input_line) -> edit_status),
        },
        edit_binding {
            key: rp_key {
                sym: XK_f as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_forward_char as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Right as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_forward_char as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_b as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_backward_char as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Left as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_backward_char as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_f as KeySym,
                state: RP_META_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_forward_word as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_b as KeySym,
                state: RP_META_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_backward_word as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_a as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_beginning_of_line as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Home as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_beginning_of_line as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_e as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_end_of_line as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_End as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_end_of_line as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_d as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_delete_char as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Delete as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_delete_char as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_BackSpace as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_backward_delete_char
                    as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_h as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_backward_delete_char
                    as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_BackSpace as KeySym,
                state: RP_META_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_backward_kill_word
                    as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_d as KeySym,
                state: RP_META_MASK as ::core::ffi::c_uint,
            },
            func: Some(editor_kill_word as unsafe extern "C" fn(*mut rp_input_line) -> edit_status),
        },
        edit_binding {
            key: rp_key {
                sym: XK_k as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(editor_kill_line as unsafe extern "C" fn(*mut rp_input_line) -> edit_status),
        },
        edit_binding {
            key: rp_key {
                sym: XK_u as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_backward_kill_line
                    as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_y as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_paste_selection as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_p as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_history_previous as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Up as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_history_previous as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_n as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(
                editor_history_next as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Down as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_history_next as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Return as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(editor_enter as unsafe extern "C" fn(*mut rp_input_line) -> edit_status),
        },
        edit_binding {
            key: rp_key {
                sym: XK_m as KeySym,
                state: RP_CONTROL_MASK as ::core::ffi::c_uint,
            },
            func: Some(editor_enter as unsafe extern "C" fn(*mut rp_input_line) -> edit_status),
        },
        edit_binding {
            key: rp_key {
                sym: XK_KP_Enter as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(editor_enter as unsafe extern "C" fn(*mut rp_input_line) -> edit_status),
        },
        edit_binding {
            key: rp_key {
                sym: XK_Tab as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_complete_next as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: XK_ISO_Left_Tab as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: Some(
                editor_complete_prev as unsafe extern "C" fn(*mut rp_input_line) -> edit_status,
            ),
        },
        edit_binding {
            key: rp_key {
                sym: 0 as KeySym,
                state: 0 as ::core::ffi::c_uint,
            },
            func: None,
        },
    ]
};
#[no_mangle]
pub unsafe extern "C" fn input_line_new(
    mut prompt: *mut ::core::ffi::c_char,
    mut preinput: *mut ::core::ffi::c_char,
    mut history_id: ::core::ffi::c_int,
    mut style: completion_styles,
    mut fn_0: completion_fn,
) -> *mut rp_input_line {
    let mut line: *mut rp_input_line = ::core::ptr::null_mut::<rp_input_line>();
    let mut length: size_t = 0;
    line = xmalloc(::core::mem::size_of::<rp_input_line>() as size_t) as *mut rp_input_line;
    (*line).prompt = prompt;
    (*line).compl = completions_new(fn_0, style);
    (*line).history_id = history_id;
    length = strlen(preinput);
    (*line).size = length.wrapping_add(1 as size_t).wrapping_add(100 as size_t);
    (*line).buffer = xmalloc((*line).size) as *mut ::core::ffi::c_char;
    memcpy(
        (*line).buffer as *mut ::core::ffi::c_void,
        preinput as *const ::core::ffi::c_void,
        length,
    );
    *(*line).buffer.offset(length as isize) = '\0' as i32 as ::core::ffi::c_char;
    (*line).length = length;
    (*line).position = (*line).length;
    return line;
}
#[no_mangle]
pub unsafe extern "C" fn input_line_free(mut line: *mut rp_input_line) {
    completions_free((*line).compl);
    free((*line).buffer as *mut ::core::ffi::c_void);
    free(line as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn execute_edit_action(
    mut line: *mut rp_input_line,
    mut ch: KeySym,
    mut modifier: ::core::ffi::c_uint,
    mut keysym_buf: *mut ::core::ffi::c_char,
) -> edit_status {
    let mut binding: *mut edit_binding = ::core::ptr::null_mut::<edit_binding>();
    let mut found_binding: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut status: edit_status = EDIT_INSERT;
    binding = &raw mut edit_bindings as *mut edit_binding as *mut edit_binding;
    while (*binding).func.is_some() {
        if ch == (*binding).key.sym && modifier == (*binding).key.state {
            found_binding = 1 as ::core::ffi::c_int;
            break;
        } else {
            binding = binding.offset(1);
        }
    }
    if found_binding != 0 {
        status = (*binding).func.expect("non-null function pointer")(line);
    } else if modifier != 0 {
        status = editor_no_action(line);
    } else {
        status = editor_insert(line, keysym_buf);
    }
    return status;
}
unsafe extern "C" fn editor_forward_char(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == (*line).length {
        return EDIT_NO_OP;
    }
    if defaults.utf8_locale != 0
        && *(*line).buffer.offset((*line).position as isize) as ::core::ffi::c_int
            & 0xc0 as ::core::ffi::c_int
            == 0xc0 as ::core::ffi::c_int
    {
        loop {
            (*line).position = (*line).position.wrapping_add(1);
            if !(defaults.utf8_locale != 0
                && *(*line).buffer.offset((*line).position as isize) as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    == 0x80 as ::core::ffi::c_int)
            {
                break;
            }
        }
    } else {
        (*line).position = (*line).position.wrapping_add(1);
    }
    return EDIT_MOVE;
}
unsafe extern "C" fn editor_backward_char(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == 0 as size_t {
        return EDIT_NO_OP;
    }
    loop {
        (*line).position = (*line).position.wrapping_sub(1);
        if !((*line).position > 0 as size_t
            && (defaults.utf8_locale != 0
                && *(*line).buffer.offset((*line).position as isize) as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    == 0x80 as ::core::ffi::c_int))
        {
            break;
        }
    }
    return EDIT_MOVE;
}
unsafe extern "C" fn editor_forward_word(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == (*line).length {
        return EDIT_NO_OP;
    }
    while (*line).position < (*line).length
        && *(*__ctype_b_loc()).offset(*(*line).buffer.offset((*line).position as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        (*line).position = (*line).position.wrapping_add(1);
    }
    while (*line).position < (*line).length
        && (*(*__ctype_b_loc()).offset(*(*line).buffer.offset((*line).position as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            || defaults.utf8_locale != 0
                && *(*line).buffer.offset((*line).position as isize) as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    != 0)
    {
        (*line).position = (*line).position.wrapping_add(1);
    }
    return EDIT_MOVE;
}
unsafe extern "C" fn editor_backward_word(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == 0 as size_t {
        return EDIT_NO_OP;
    }
    while (*line).position > 0 as size_t
        && *(*__ctype_b_loc()).offset(*(*line).buffer.offset((*line).position as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        (*line).position = (*line).position.wrapping_sub(1);
    }
    while (*line).position > 0 as size_t
        && (*(*__ctype_b_loc()).offset(*(*line).buffer.offset((*line).position as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            || defaults.utf8_locale != 0
                && *(*line).buffer.offset((*line).position as isize) as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    != 0)
    {
        (*line).position = (*line).position.wrapping_sub(1);
    }
    return EDIT_MOVE;
}
unsafe extern "C" fn editor_beginning_of_line(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == 0 as size_t {
        return EDIT_NO_OP;
    } else {
        (*line).position = 0 as size_t;
        return EDIT_MOVE;
    };
}
unsafe extern "C" fn editor_end_of_line(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == (*line).length {
        return EDIT_NO_OP;
    } else {
        (*line).position = (*line).length;
        return EDIT_MOVE;
    };
}
unsafe extern "C" fn editor_delete_char(mut line: *mut rp_input_line) -> edit_status {
    let mut diff: size_t = 0 as size_t;
    if (*line).position == (*line).length {
        return EDIT_NO_OP;
    }
    if defaults.utf8_locale != 0
        && *(*line).buffer.offset((*line).position as isize) as ::core::ffi::c_int
            & 0xc0 as ::core::ffi::c_int
            == 0xc0 as ::core::ffi::c_int
    {
        loop {
            diff = diff.wrapping_add(1);
            if !(defaults.utf8_locale != 0
                && *(*line)
                    .buffer
                    .offset((*line).position.wrapping_add(diff) as isize)
                    as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    == 0x80 as ::core::ffi::c_int)
            {
                break;
            }
        }
    } else {
        diff = diff.wrapping_add(1);
    }
    memmove(
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        (*line)
            .buffer
            .offset((*line).position.wrapping_add(diff) as isize)
            as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*line)
            .length
            .wrapping_sub((*line).position)
            .wrapping_add(diff)
            .wrapping_add(1 as size_t),
    );
    (*line).length = (*line).length.wrapping_sub(diff);
    return EDIT_DELETE;
}
unsafe extern "C" fn editor_backward_delete_char(mut line: *mut rp_input_line) -> edit_status {
    let mut diff: size_t = 1 as size_t;
    if (*line).position == 0 as size_t {
        return EDIT_NO_OP;
    }
    while (*line).position.wrapping_sub(diff) > 0 as size_t
        && (defaults.utf8_locale != 0
            && *(*line)
                .buffer
                .offset((*line).position.wrapping_sub(diff) as isize)
                as ::core::ffi::c_int
                & 0xc0 as ::core::ffi::c_int
                == 0x80 as ::core::ffi::c_int)
    {
        diff = diff.wrapping_add(1);
    }
    memmove(
        (*line)
            .buffer
            .offset((*line).position.wrapping_sub(diff) as isize)
            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*line)
            .length
            .wrapping_sub((*line).position)
            .wrapping_add(1 as size_t),
    );
    (*line).position = (*line).position.wrapping_sub(diff);
    (*line).length = (*line).length.wrapping_sub(diff);
    return EDIT_DELETE;
}
unsafe extern "C" fn editor_kill_word(mut line: *mut rp_input_line) -> edit_status {
    let mut diff: size_t = 0 as size_t;
    if (*line).position == (*line).length {
        return EDIT_NO_OP;
    }
    while (*line).position.wrapping_add(diff) < (*line).length
        && *(*__ctype_b_loc()).offset(
            *(*line)
                .buffer
                .offset((*line).position.wrapping_add(diff) as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        diff = diff.wrapping_add(1);
    }
    while (*line).position.wrapping_add(diff) < (*line).length
        && (*(*__ctype_b_loc()).offset(
            *(*line)
                .buffer
                .offset((*line).position.wrapping_add(diff) as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            || defaults.utf8_locale != 0
                && *(*line)
                    .buffer
                    .offset((*line).position.wrapping_add(diff) as isize)
                    as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    != 0)
    {
        diff = diff.wrapping_add(1);
    }
    set_nselection(
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char,
        diff as ::core::ffi::c_int,
    );
    memmove(
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        (*line)
            .buffer
            .offset((*line).position.wrapping_add(diff) as isize)
            as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*line)
            .length
            .wrapping_sub((*line).position)
            .wrapping_add(diff)
            .wrapping_add(1 as size_t),
    );
    (*line).length = (*line).length.wrapping_sub(diff);
    return EDIT_DELETE;
}
unsafe extern "C" fn editor_backward_kill_word(mut line: *mut rp_input_line) -> edit_status {
    let mut diff: size_t = 1 as size_t;
    if (*line).position == 0 as size_t {
        return EDIT_NO_OP;
    }
    while (*line).position.wrapping_sub(diff) > 0 as size_t
        && *(*__ctype_b_loc()).offset(
            *(*line)
                .buffer
                .offset((*line).position.wrapping_sub(diff) as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        diff = diff.wrapping_add(1);
    }
    while (*line).position.wrapping_sub(diff) > 0 as size_t
        && (*(*__ctype_b_loc()).offset(
            *(*line)
                .buffer
                .offset((*line).position.wrapping_sub(diff) as isize)
                as ::core::ffi::c_uchar as ::core::ffi::c_int as isize,
        ) as ::core::ffi::c_int
            & _ISalnum as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            || defaults.utf8_locale != 0
                && *(*line)
                    .buffer
                    .offset((*line).position.wrapping_sub(diff) as isize)
                    as ::core::ffi::c_int
                    & 0xc0 as ::core::ffi::c_int
                    != 0)
    {
        diff = diff.wrapping_add(1);
    }
    set_nselection(
        (*line)
            .buffer
            .offset((*line).position.wrapping_sub(diff) as isize)
            as *mut ::core::ffi::c_char,
        diff as ::core::ffi::c_int,
    );
    memmove(
        (*line)
            .buffer
            .offset((*line).position.wrapping_sub(diff) as isize)
            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*line)
            .length
            .wrapping_sub((*line).position)
            .wrapping_add(1 as size_t),
    );
    (*line).position = (*line).position.wrapping_sub(diff);
    (*line).length = (*line).length.wrapping_sub(diff);
    return EDIT_DELETE;
}
unsafe extern "C" fn editor_kill_line(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == (*line).length {
        return EDIT_NO_OP;
    }
    set_selection((*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char);
    (*line).length = (*line).position;
    *(*line).buffer.offset((*line).length as isize) = '\0' as i32 as ::core::ffi::c_char;
    return EDIT_DELETE;
}
unsafe extern "C" fn backward_kill_line(mut line: *mut rp_input_line) {
    memmove(
        (*line).buffer.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*line)
            .length
            .wrapping_sub((*line).position)
            .wrapping_add(1 as size_t),
    );
    (*line).length = (*line).length.wrapping_sub((*line).position);
    (*line).position = 0 as size_t;
}
unsafe extern "C" fn editor_backward_kill_line(mut line: *mut rp_input_line) -> edit_status {
    if (*line).position == 0 as size_t {
        return EDIT_NO_OP;
    }
    set_nselection((*line).buffer, (*line).position as ::core::ffi::c_int);
    backward_kill_line(line);
    return EDIT_DELETE;
}
unsafe extern "C" fn editor_history_previous(mut line: *mut rp_input_line) -> edit_status {
    let mut entry: *const ::core::ffi::c_char = history_previous((*line).history_id);
    if !entry.is_null() {
        if saved_command.is_null() {
            *(*line).buffer.offset((*line).length as isize) = '\0' as i32 as ::core::ffi::c_char;
            saved_command = xstrdup((*line).buffer);
        }
        free((*line).buffer as *mut ::core::ffi::c_void);
        (*line).buffer = xstrdup(entry);
        (*line).length = strlen((*line).buffer);
        (*line).size = (*line).length.wrapping_add(1 as size_t);
        (*line).position = (*line).length;
    } else {
        return EDIT_NO_OP;
    }
    return EDIT_INSERT;
}
unsafe extern "C" fn editor_history_next(mut line: *mut rp_input_line) -> edit_status {
    let mut entry: *const ::core::ffi::c_char = history_next((*line).history_id);
    if !entry.is_null() {
        free((*line).buffer as *mut ::core::ffi::c_void);
        (*line).buffer = xstrdup(entry);
    } else if !saved_command.is_null() {
        free((*line).buffer as *mut ::core::ffi::c_void);
        (*line).buffer = saved_command;
        saved_command = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else {
        return EDIT_NO_OP;
    }
    (*line).length = strlen((*line).buffer);
    (*line).size = (*line).length.wrapping_add(1 as size_t);
    (*line).position = (*line).length;
    return EDIT_INSERT;
}
unsafe extern "C" fn editor_abort(mut line: *mut rp_input_line) -> edit_status {
    return EDIT_ABORT;
}
unsafe extern "C" fn editor_no_action(mut line: *mut rp_input_line) -> edit_status {
    return EDIT_NO_OP;
}
unsafe extern "C" fn editor_insert(
    mut line: *mut rp_input_line,
    mut keysym_buf: *mut ::core::ffi::c_char,
) -> edit_status {
    let mut nbytes: size_t = 0;
    nbytes = strlen(keysym_buf);
    if (*line).length.wrapping_add(nbytes) > (*line).size.wrapping_sub(1 as size_t) {
        (*line).size = (*line)
            .size
            .wrapping_add(nbytes.wrapping_add(100 as size_t));
        (*line).buffer = xrealloc((*line).buffer as *mut ::core::ffi::c_void, (*line).size)
            as *mut ::core::ffi::c_char;
    }
    memmove(
        (*line)
            .buffer
            .offset((*line).position.wrapping_add(nbytes) as isize)
            as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (*line)
            .length
            .wrapping_sub((*line).position)
            .wrapping_add(1 as size_t),
    );
    memcpy(
        (*line).buffer.offset((*line).position as isize) as *mut ::core::ffi::c_char
            as *mut ::core::ffi::c_void,
        keysym_buf as *const ::core::ffi::c_void,
        nbytes,
    );
    (*line).length = (*line).length.wrapping_add(nbytes);
    (*line).position = (*line).position.wrapping_add(nbytes);
    return EDIT_INSERT;
}
unsafe extern "C" fn editor_enter(mut line: *mut rp_input_line) -> edit_status {
    let mut result: ::core::ffi::c_int = 0;
    let mut expansion: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    *(*line).buffer.offset((*line).length as isize) = '\0' as i32 as ::core::ffi::c_char;
    if defaults.history_expansion == 0 {
        history_add((*line).history_id, (*line).buffer);
        return EDIT_DONE;
    }
    result = history_expand_line((*line).history_id, (*line).buffer, &raw mut expansion);
    if result == -(1 as ::core::ffi::c_int) || result == 2 as ::core::ffi::c_int {
        marked_message_printf(
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            expansion,
        );
        free(expansion as *mut ::core::ffi::c_void);
        return EDIT_ABORT;
    } else {
        history_add((*line).history_id, expansion);
        free((*line).buffer as *mut ::core::ffi::c_void);
        (*line).buffer = expansion;
    }
    return EDIT_DONE;
}
unsafe extern "C" fn editor_paste_selection(mut line: *mut rp_input_line) -> edit_status {
    let mut text: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    text = get_selection();
    if !text.is_null() {
        editor_insert(line, text);
        free(text as *mut ::core::ffi::c_void);
        return EDIT_INSERT;
    } else {
        return EDIT_NO_OP;
    };
}
unsafe extern "C" fn editor_complete(
    mut line: *mut rp_input_line,
    mut direction: ::core::ffi::c_int,
) -> edit_status {
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    tmp = xmalloc((*line).position.wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
    memcpy(
        tmp as *mut ::core::ffi::c_void,
        (*line).buffer as *const ::core::ffi::c_void,
        (*line).position,
    );
    *tmp.offset((*line).position as isize) = '\0' as i32 as ::core::ffi::c_char;
    s = completions_complete((*line).compl, tmp, direction);
    free(tmp as *mut ::core::ffi::c_void);
    if s.is_null() {
        return EDIT_NO_OP;
    }
    backward_kill_line(line);
    editor_insert(line, s);
    return EDIT_COMPLETE;
}
unsafe extern "C" fn editor_complete_next(mut line: *mut rp_input_line) -> edit_status {
    return editor_complete(line, COMPLETION_NEXT);
}
unsafe extern "C" fn editor_complete_prev(mut line: *mut rp_input_line) -> edit_status {
    return editor_complete(line, COMPLETION_PREVIOUS);
}
