extern "C" {
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn list_del(entry: *mut list_head);
    fn list_add_tail(new: *mut list_head, head: *mut list_head);
    fn command(interactive: ::core::ffi::c_int, data: *mut ::core::ffi::c_char) -> *mut cmdret;
    fn cmdret_free(ret: *mut cmdret);
    static mut rp_hook_db: [rp_hook_db_entry; 0];
    fn sbuf_free(b: *mut sbuf);
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn message(s: *mut ::core::ffi::c_char);
}
pub type size_t = usize;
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
pub struct rp_hook_db_entry {
    pub name: *mut ::core::ffi::c_char,
    pub hook: *mut list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cmdret {
    pub output: *mut ::core::ffi::c_char,
    pub success: ::core::ffi::c_int,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn hook_add(mut hook: *mut list_head, mut s: *mut sbuf) {
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    cur = ({
        let mut __mptr: *const list_head = (*hook).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    while &raw mut (*cur).node != hook {
        if strcmp(sbuf_get(cur), sbuf_get(s)) == 0 {
            sbuf_free(s);
            return;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
    }
    list_add_tail(&raw mut (*s).node, hook);
}
#[no_mangle]
pub unsafe extern "C" fn hook_remove(mut hook: *mut list_head, mut s: *mut sbuf) {
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    iter = (*hook).next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    tmp = (*iter).next;
    while iter != hook {
        if strcmp(sbuf_get(cur), sbuf_get(s)) == 0 {
            list_del(&raw mut (*cur).node);
            sbuf_free(cur);
        }
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
        tmp = (*iter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn hook_run(mut hook: *mut list_head) {
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut result: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    cur = ({
        let mut __mptr: *const list_head = (*hook).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    while &raw mut (*cur).node != hook {
        result = command(1 as ::core::ffi::c_int, sbuf_get(cur));
        if !result.is_null() {
            if !(*result).output.is_null() {
                message((*result).output);
            }
            cmdret_free(result);
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
    }
}
#[no_mangle]
pub unsafe extern "C" fn hook_lookup(mut s: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut entry: *mut rp_hook_db_entry = ::core::ptr::null_mut::<rp_hook_db_entry>();
    entry = &raw mut rp_hook_db as *mut rp_hook_db_entry;
    while !(*entry).name.is_null() {
        if strcmp(s, (*entry).name) == 0 {
            return (*entry).hook;
        }
        entry = entry.offset(1);
    }
    return ::core::ptr::null_mut::<list_head>();
}
