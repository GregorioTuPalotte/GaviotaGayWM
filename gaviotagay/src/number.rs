extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn free(__ptr: *mut ::core::ffi::c_void);
    static mut stdout: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xrealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct numset {
    pub numbers_taken: *mut ::core::ffi::c_int,
    pub num_taken: ::core::ffi::c_int,
    pub max_taken: ::core::ffi::c_int,
}
unsafe extern "C" fn numset_init(mut ns: *mut numset) {
    (*ns).max_taken = 10 as ::core::ffi::c_int;
    (*ns).num_taken = 0 as ::core::ffi::c_int;
    (*ns).numbers_taken = xmalloc(
        ((*ns).max_taken as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as size_t),
    ) as *mut ::core::ffi::c_int;
}
unsafe extern "C" fn numset_num_is_taken(
    mut ns: *mut numset,
    mut n: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*ns).num_taken {
        if *(*ns).numbers_taken.offset(i as isize) == n {
            return 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn numset_find_empty_cell(mut ns: *mut numset) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*ns).num_taken {
        if *(*ns).numbers_taken.offset(i as isize) == -(1 as ::core::ffi::c_int) {
            return i;
        }
        i += 1;
    }
    if (*ns).num_taken >= (*ns).max_taken {
        (*ns).max_taken *= 2 as ::core::ffi::c_int;
        (*ns).numbers_taken = xrealloc(
            (*ns).numbers_taken as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul((*ns).max_taken as size_t),
        ) as *mut ::core::ffi::c_int;
    }
    (*ns).num_taken += 1;
    return (*ns).num_taken - 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn numset_add_num(
    mut ns: *mut numset,
    mut n: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ec: ::core::ffi::c_int = 0;
    if numset_num_is_taken(ns, n) != 0 {
        return 0 as ::core::ffi::c_int;
    }
    ec = numset_find_empty_cell(ns);
    *(*ns).numbers_taken.offset(ec as isize) = n;
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn numset_request(mut ns: *mut numset) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while numset_add_num(ns, i) == 0 {
        i += 1;
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn numset_release(mut ns: *mut numset, mut n: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    if n < 0 as ::core::ffi::c_int {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"number.c\0" as *const u8 as *const ::core::ffi::c_char,
            114 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(
            b"ns=%p Attempt to release %d!\n\0" as *const u8 as *const ::core::ffi::c_char,
            ns,
            n,
        );
        fflush(stdout);
    }
    i = 0 as ::core::ffi::c_int;
    while i < (*ns).num_taken {
        if *(*ns).numbers_taken.offset(i as isize) == n {
            *(*ns).numbers_taken.offset(i as isize) = -(1 as ::core::ffi::c_int);
            return;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn numset_new() -> *mut numset {
    let mut ns: *mut numset = ::core::ptr::null_mut::<numset>();
    ns = xmalloc(::core::mem::size_of::<numset>() as size_t) as *mut numset;
    numset_init(ns);
    return ns;
}
#[no_mangle]
pub unsafe extern "C" fn numset_free(mut ns: *mut numset) {
    free((*ns).numbers_taken as *mut ::core::ffi::c_void);
    free(ns as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn numset_clear(mut ns: *mut numset) {
    (*ns).num_taken = 0 as ::core::ffi::c_int;
}
