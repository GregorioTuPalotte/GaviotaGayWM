extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _XOC;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn free(__ptr: *mut ::core::ffi::c_void);
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn getline(
        __lineptr: *mut *mut ::core::ffi::c_char,
        __n: *mut size_t,
        __stream: *mut FILE,
    ) -> __ssize_t;
    fn fputs(__s: *const ::core::ffi::c_char, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn ferror(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn list_del(entry: *mut list_head);
    fn list_add_tail(new: *mut list_head, head: *mut list_head);
    fn fchmod(__fd: ::core::ffi::c_int, __mode: __mode_t) -> ::core::ffi::c_int;
    static mut defaults: rp_defaults;
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free_struct(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_printf(b: *mut sbuf, fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn get_homedir() -> *const ::core::ffi::c_char;
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
}
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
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
pub type ssize_t = isize;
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
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const hist_COUNT: C2RustUnnamed_0 = 13;
pub const hist_OTHER: C2RustUnnamed_0 = 12;
pub const hist_PROMPT: C2RustUnnamed_0 = 11;
pub const hist_VARIABLE: C2RustUnnamed_0 = 10;
pub const hist_HOOK: C2RustUnnamed_0 = 9;
pub const hist_GROUP: C2RustUnnamed_0 = 8;
pub const hist_GRAVITY: C2RustUnnamed_0 = 7;
pub const hist_WINDOW: C2RustUnnamed_0 = 6;
pub const hist_KEY: C2RustUnnamed_0 = 5;
pub const hist_KEYMAP: C2RustUnnamed_0 = 4;
pub const hist_SELECT: C2RustUnnamed_0 = 3;
pub const hist_SHELLCMD: C2RustUnnamed_0 = 2;
pub const hist_COMMAND: C2RustUnnamed_0 = 1;
pub const hist_NONE: C2RustUnnamed_0 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct history {
    pub head: list_head,
    pub current: *mut list_head,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct history_item {
    pub node: list_head,
    pub line: *mut ::core::ffi::c_char,
}
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const HISTORY_FILE: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b".ratpoison_history\0")
};
unsafe extern "C" fn get_history_filename() -> *mut ::core::ffi::c_char {
    let mut homedir: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    homedir = get_homedir();
    if !homedir.is_null() {
        let mut buf: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        buf = sbuf_new(0 as size_t);
        sbuf_printf(
            buf,
            b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            homedir,
            HISTORY_FILE.as_ptr(),
        );
        filename = sbuf_free_struct(buf);
    } else {
        filename = xstrdup(HISTORY_FILE.as_ptr());
    }
    return filename;
}
unsafe extern "C" fn extract_shell_part(
    mut p: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if strncmp(
        p,
        b"exec\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
    ) != 0
        && strncmp(
            p,
            b"verbexec\0" as *const u8 as *const ::core::ffi::c_char,
            8 as size_t,
        ) != 0
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    while *p as ::core::ffi::c_int != 0
        && *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        p = p.offset(1);
    }
    while *p as ::core::ffi::c_int != 0
        && *(*__ctype_b_loc()).offset(*p as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        p = p.offset(1);
    }
    if *p != 0 {
        return p;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
static mut histories: [history; 13] = [history {
    head: list_head {
        next: ::core::ptr::null::<list_head>() as *mut list_head,
        prev: ::core::ptr::null::<list_head>() as *mut list_head,
    },
    current: ::core::ptr::null::<list_head>() as *mut list_head,
    count: 0,
}; 13];
unsafe extern "C" fn history_add_upto(
    mut history_id: ::core::ffi::c_int,
    mut item: *const ::core::ffi::c_char,
    mut max: size_t,
) {
    let mut h: *mut history = (&raw mut histories as *mut history).offset(history_id as isize);
    let mut i: *mut history_item = ::core::ptr::null_mut::<history_item>();
    if item.is_null()
        || *item as ::core::ffi::c_int == '\0' as i32
        || *(*__ctype_b_loc()).offset(*item as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        return;
    }
    i = ({
        let mut __mptr: *const list_head = histories[history_id as usize].head.prev;
        (__mptr as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
            as *mut history_item
    }) as *mut history_item;
    if &raw mut (*i).node
        == &raw mut (*(&raw mut histories as *mut history).offset(history_id as isize)).head
    {
        i = ::core::ptr::null_mut::<history_item>();
    }
    if !i.is_null() && strcmp((*i).line, item) == 0 {
        return;
    }
    if history_id == hist_COMMAND as ::core::ffi::c_int {
        let mut p: *const ::core::ffi::c_char = extract_shell_part(item);
        if !p.is_null() {
            history_add_upto(hist_SHELLCMD as ::core::ffi::c_int, p, max);
        }
    }
    if defaults.history_compaction != 0 && max != INT_MAX as size_t {
        let mut l: *mut list_head = ::core::ptr::null_mut::<list_head>();
        l = (*h).head.prev;
        while !l.is_null() && l != &raw mut (*h).head {
            if strcmp(
                (*({
                    let mut __mptr: *const list_head = l;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(0 as ::core::ffi::c_ulong as isize))
                        as *mut history_item
                }))
                .line,
                item,
            ) == 0
            {
                list_del(l);
                list_add_tail(l, &raw mut (*h).head);
                return;
            }
            l = (*l).prev;
        }
    }
    while (*h).count >= max {
        i = ({
            let mut __mptr: *const list_head = (*h).head.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
                as *mut history_item
        }) as *mut history_item;
        if &raw mut (*i).node == &raw mut (*h).head {
            i = ::core::ptr::null_mut::<history_item>();
        }
        if i.is_null() {
            (*h).count = 0 as size_t;
            break;
        } else {
            list_del(&raw mut (*i).node);
            free((*i).line as *mut ::core::ffi::c_void);
            free(i as *mut ::core::ffi::c_void);
            (*h).count = (*h).count.wrapping_sub(1);
        }
    }
    if max == 0 as size_t {
        return;
    }
    i = xmalloc(::core::mem::size_of::<history_item>() as size_t) as *mut history_item;
    (*i).line = xstrdup(item);
    list_add_tail(&raw mut (*i).node, &raw mut (*h).head);
    (*h).count = (*h).count.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn history_add(
    mut history_id: ::core::ffi::c_int,
    mut item: *const ::core::ffi::c_char,
) {
    history_add_upto(history_id, item, defaults.history_size as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn history_load() {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut f: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s: size_t = 0 as size_t;
    let mut linelen: ssize_t = 0;
    let mut id: ::core::ffi::c_int = 0;
    id = hist_NONE as ::core::ffi::c_int;
    while id < hist_COUNT as ::core::ffi::c_int {
        histories[id as usize].head.next =
            &raw mut (*(&raw mut histories as *mut history).offset(id as isize)).head;
        histories[id as usize].head.prev =
            &raw mut (*(&raw mut histories as *mut history).offset(id as isize)).head;
        histories[id as usize].current =
            &raw mut (*(&raw mut histories as *mut history).offset(id as isize)).head;
        histories[id as usize].count = 0 as size_t;
        id += 1;
    }
    filename = get_history_filename();
    if filename.is_null() {
        return;
    }
    f = fopen(filename, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if f.is_null() {
        free(filename as *mut ::core::ffi::c_void);
        return;
    }
    loop {
        linelen = getline(&raw mut line, &raw mut s, f) as ssize_t;
        if !(linelen >= 0 as ssize_t) {
            break;
        }
        while linelen > 0 as ssize_t
            && (*line.offset((linelen - 1 as ssize_t) as isize) as ::core::ffi::c_int
                == '\n' as i32
                || *line.offset((linelen - 1 as ssize_t) as isize) as ::core::ffi::c_int
                    == '\r' as i32)
        {
            linelen -= 1;
            *line.offset(linelen as isize) = '\0' as i32 as ::core::ffi::c_char;
        }
        if linelen == 0 as ssize_t {
            continue;
        }
        history_add_upto(hist_COMMAND as ::core::ffi::c_int, line, INT_MAX as size_t);
    }
    free(line as *mut ::core::ffi::c_void);
    if ferror(f) != 0 {
        fclose(f);
        free(filename as *mut ::core::ffi::c_void);
        return;
    }
    fclose(f) != 0;
    free(filename as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn history_save() {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut f: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut item: *mut history_item = ::core::ptr::null_mut::<history_item>();
    if defaults.history_size == 0 {
        return;
    }
    filename = get_history_filename();
    if filename.is_null() {
        return;
    }
    f = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if f.is_null() {
        free(filename as *mut ::core::ffi::c_void);
        return;
    }
    if fchmod(fileno(f), 0o600 as __mode_t) == -(1 as ::core::ffi::c_int) {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"history.c\0" as *const u8 as *const ::core::ffi::c_char,
            256 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"ratpoison: could not change mode to 0600 on %s - %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            filename,
            strerror(*__errno_location()),
        );
        fflush(stdout);
    }
    item = ({
        let mut __mptr: *const list_head = histories[hist_COMMAND as ::core::ffi::c_int as usize]
            .head
            .next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
            as *mut history_item
    }) as *mut history_item;
    while &raw mut (*item).node
        != &raw mut (*(&raw mut histories as *mut history)
            .offset(hist_COMMAND as ::core::ffi::c_int as isize))
        .head
    {
        fputs((*item).line, f);
        putc('\n' as i32, f);
        item = ({
            let mut __mptr: *const list_head = (*item).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
                as *mut history_item
        }) as *mut history_item;
    }
    if ferror(f) != 0 {
        fclose(f);
        free(filename as *mut ::core::ffi::c_void);
        return;
    }
    fclose(f) != 0;
    free(filename as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn history_reset() {
    let mut id: ::core::ffi::c_int = 0;
    id = hist_NONE as ::core::ffi::c_int;
    while id < hist_COUNT as ::core::ffi::c_int {
        histories[id as usize].current =
            &raw mut (*(&raw mut histories as *mut history).offset(id as isize)).head;
        id += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn history_previous(
    mut history_id: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    if history_id == hist_NONE as ::core::ffi::c_int {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if histories[history_id as usize].current == histories[history_id as usize].head.next {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    histories[history_id as usize].current = (*histories[history_id as usize].current).prev;
    return (*({
        let mut __mptr: *const list_head = histories[history_id as usize].current;
        (__mptr as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
            as *mut history_item
    }))
    .line;
}
#[no_mangle]
pub unsafe extern "C" fn history_next(
    mut history_id: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    if history_id == hist_NONE as ::core::ffi::c_int {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if histories[history_id as usize].current
        == &raw mut (*(&raw mut histories as *mut history).offset(history_id as isize)).head
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    histories[history_id as usize].current = (*histories[history_id as usize].current).next;
    if histories[history_id as usize].current
        == &raw mut (*(&raw mut histories as *mut history).offset(history_id as isize)).head
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return (*({
        let mut __mptr: *const list_head = histories[history_id as usize].current;
        (__mptr as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
            as *mut history_item
    }))
    .line;
}
#[no_mangle]
pub unsafe extern "C" fn history_expand_line(
    mut history_id: ::core::ffi::c_int,
    mut string: *mut ::core::ffi::c_char,
    mut output: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    *output = xstrdup(string);
    return 0 as ::core::ffi::c_int;
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
