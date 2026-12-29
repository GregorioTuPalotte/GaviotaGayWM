extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xrealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn xvsprintf(
        fmt: *mut ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> *mut ::core::ffi::c_char;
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
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn sbuf_new(mut initsz: size_t) -> *mut sbuf {
    let mut b: *mut sbuf = xmalloc(::core::mem::size_of::<sbuf>() as size_t) as *mut sbuf;
    if initsz < 1 as size_t {
        initsz = 1 as size_t;
    }
    (*b).data = xmalloc(initsz) as *mut ::core::ffi::c_char;
    (*b).maxsz = initsz;
    *(*b).data.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    (*b).len = 0 as size_t;
    return b;
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_free(mut b: *mut sbuf) {
    if !b.is_null() {
        free((*b).data as *mut ::core::ffi::c_void);
        free(b as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_free_struct(mut b: *mut sbuf) -> *mut ::core::ffi::c_char {
    if !b.is_null() {
        let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        tmp = (*b).data;
        free(b as *mut ::core::ffi::c_void);
        return tmp;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_nconcat(
    mut b: *mut sbuf,
    mut str: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut minsz: size_t = (*b)
        .len
        .wrapping_add(len as size_t)
        .wrapping_add(1 as size_t);
    if (*b).maxsz < minsz {
        (*b).data =
            xrealloc((*b).data as *mut ::core::ffi::c_void, minsz) as *mut ::core::ffi::c_char;
        (*b).maxsz = minsz;
    }
    memcpy(
        (*b).data.offset((*b).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        minsz.wrapping_sub((*b).len).wrapping_sub(1 as size_t),
    );
    (*b).len = minsz.wrapping_sub(1 as size_t);
    *(*b).data.offset((*b).len as isize) = 0 as ::core::ffi::c_char;
    return (*b).data;
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_concat(
    mut b: *mut sbuf,
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    return sbuf_nconcat(b, str, strlen(str) as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_copy(
    mut b: *mut sbuf,
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    (*b).len = 0 as size_t;
    return sbuf_concat(b, str);
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_clear(mut b: *mut sbuf) -> *mut ::core::ffi::c_char {
    (*b).len = 0 as size_t;
    *(*b).data.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    return (*b).data;
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_get(mut b: *mut sbuf) -> *mut ::core::ffi::c_char {
    return (*b).data;
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_printf(
    mut b: *mut sbuf,
    mut fmt: *mut ::core::ffi::c_char,
    mut args: ...
) -> *mut ::core::ffi::c_char {
    let mut ap: ::core::ffi::VaListImpl;
    free((*b).data as *mut ::core::ffi::c_void);
    ap = args.clone();
    (*b).data = xvsprintf(fmt, ap.as_va_list());
    (*b).len = strlen((*b).data);
    (*b).maxsz = (*b).len.wrapping_add(1 as size_t);
    return (*b).data;
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_printf_concat(
    mut b: *mut sbuf,
    mut fmt: *mut ::core::ffi::c_char,
    mut args: ...
) -> *mut ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ap: ::core::ffi::VaListImpl;
    ap = args.clone();
    buffer = xvsprintf(fmt, ap.as_va_list());
    sbuf_concat(b, buffer);
    free(buffer as *mut ::core::ffi::c_void);
    return (*b).data;
}
#[no_mangle]
pub unsafe extern "C" fn sbuf_chop(mut b: *mut sbuf) {
    if (*b).len != 0 {
        (*b).len = (*b).len.wrapping_sub(1);
        *(*b).data.offset((*b).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
