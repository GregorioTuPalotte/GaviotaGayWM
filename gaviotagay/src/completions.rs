extern "C" {
    fn strcasestr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn list_splice(list: *mut list_head, head: *mut list_head);
    fn list_del(entry: *mut list_head);
    fn sbuf_free(b: *mut sbuf);
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn str_comp(
        s1: *mut ::core::ffi::c_char,
        s2: *mut ::core::ffi::c_char,
        len: size_t,
    ) -> ::core::ffi::c_int;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const COMPLETION_NEXT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const COMPLETION_PREVIOUS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn completions_new(
    mut list_fn: completion_fn,
    mut style: completion_styles,
) -> *mut rp_completions {
    let mut c: *mut rp_completions = ::core::ptr::null_mut::<rp_completions>();
    c = xmalloc(::core::mem::size_of::<rp_completions>() as size_t) as *mut rp_completions;
    (*c).completion_list.next = &raw mut (*c).completion_list;
    (*c).completion_list.prev = &raw mut (*c).completion_list;
    (*c).complete_fn = list_fn;
    (*c).last_match = ::core::ptr::null_mut::<sbuf>();
    (*c).partial = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*c).virgin = 1 as ::core::ffi::c_ushort;
    (*c).style = style;
    return c;
}
#[no_mangle]
pub unsafe extern "C" fn completions_free(mut c: *mut rp_completions) {
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = (*c).completion_list.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    tmp = (*iter).next;
    while iter != &raw mut (*c).completion_list {
        list_del(&raw mut (*cur).node);
        sbuf_free(cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
        tmp = (*iter).next;
    }
    free((*c).partial as *mut ::core::ffi::c_void);
    free(c as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn completions_assign(mut c: *mut rp_completions, mut new_list: *mut list_head) {
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = (*c).completion_list.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    tmp = (*iter).next;
    while iter != &raw mut (*c).completion_list {
        list_del(&raw mut (*cur).node);
        sbuf_free(cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
        tmp = (*iter).next;
    }
    (*c).completion_list.next = &raw mut (*c).completion_list;
    (*c).completion_list.prev = &raw mut (*c).completion_list;
    list_splice(new_list, &raw mut (*c).completion_list);
    (*c).last_match = ({
        let mut __mptr: *const list_head = (*c).completion_list.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    if &raw mut (*(*c).last_match).node == &raw mut (*c).completion_list {
        (*c).last_match = ::core::ptr::null_mut::<sbuf>();
    }
}
unsafe extern "C" fn completions_update(
    mut c: *mut rp_completions,
    mut partial: *mut ::core::ffi::c_char,
) {
    let mut new_list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    new_list = (*c).complete_fn.expect("non-null function pointer")(partial);
    (*c).virgin = 0 as ::core::ffi::c_ushort;
    free((*c).partial as *mut ::core::ffi::c_void);
    (*c).partial = xstrdup(partial);
    completions_assign(c, new_list);
    free(new_list as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn completions_match(
    mut c: *mut rp_completions,
    mut completion: *mut ::core::ffi::c_char,
    mut partial: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut match_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match (*c).style as ::core::ffi::c_uint {
        0 => {
            match_0 = str_comp(completion, partial, strlen(partial));
        }
        1 => {
            match_0 = (strcasestr(completion, partial) != NULL as *mut ::core::ffi::c_char)
                as ::core::ffi::c_int;
        }
        _ => {}
    }
    return match_0;
}
unsafe extern "C" fn completions_prev_match(
    mut c: *mut rp_completions,
) -> *mut ::core::ffi::c_char {
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    cur = ({
        let mut ret: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        let mut a_head: *mut list_head = &raw mut (*c).completion_list;
        if (*(*c).last_match).node.prev == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                    as *mut sbuf
            }) as *mut sbuf;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*(*c).last_match).node.prev;
                (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                    as *mut sbuf
            }) as *mut sbuf;
        }
        ret
    }) as *mut sbuf;
    while cur != (*c).last_match {
        if completions_match(c, sbuf_get(cur), (*c).partial) != 0 {
            (*c).last_match = cur;
            return sbuf_get(cur);
        }
        cur = ({
            let mut ret: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
            let mut a_head: *mut list_head = &raw mut (*c).completion_list;
            if (*cur).node.prev == a_head {
                ret = ({
                    let mut __mptr: *const list_head = (*a_head).prev;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(24 as ::core::ffi::c_ulong as isize))
                        as *mut sbuf
                }) as *mut sbuf;
            } else {
                ret = ({
                    let mut __mptr: *const list_head = (*cur).node.prev;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(24 as ::core::ffi::c_ulong as isize))
                        as *mut sbuf
                }) as *mut sbuf;
            }
            ret
        }) as *mut sbuf;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn completions_next_match(
    mut c: *mut rp_completions,
) -> *mut ::core::ffi::c_char {
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    cur = ({
        let mut ret: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        let mut a_head: *mut list_head = &raw mut (*c).completion_list;
        if (*(*c).last_match).node.next == a_head {
            ret = ({
                let mut __mptr: *const list_head = (*a_head).next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                    as *mut sbuf
            }) as *mut sbuf;
        } else {
            ret = ({
                let mut __mptr: *const list_head = (*(*c).last_match).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                    as *mut sbuf
            }) as *mut sbuf;
        }
        ret
    }) as *mut sbuf;
    while cur != (*c).last_match {
        if completions_match(c, sbuf_get(cur), (*c).partial) != 0 {
            (*c).last_match = cur;
            return sbuf_get(cur);
        }
        cur = ({
            let mut ret: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
            let mut a_head: *mut list_head = &raw mut (*c).completion_list;
            if (*cur).node.next == a_head {
                ret = ({
                    let mut __mptr: *const list_head = (*a_head).next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(24 as ::core::ffi::c_ulong as isize))
                        as *mut sbuf
                }) as *mut sbuf;
            } else {
                ret = ({
                    let mut __mptr: *const list_head = (*cur).node.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(24 as ::core::ffi::c_ulong as isize))
                        as *mut sbuf
                }) as *mut sbuf;
            }
            ret
        }) as *mut sbuf;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn completions_complete(
    mut c: *mut rp_completions,
    mut partial: *mut ::core::ffi::c_char,
    mut direction: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    if (*c).virgin != 0 {
        completions_update(c, partial);
        if (*c).last_match.is_null() {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        if direction == COMPLETION_PREVIOUS {
            (*c).last_match = ({
                let mut ret: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
                let mut a_head: *mut list_head = &raw mut (*c).completion_list;
                if (*(*c).last_match).node.prev == a_head {
                    ret = ({
                        let mut __mptr: *const list_head = (*a_head).prev;
                        (__mptr as *mut ::core::ffi::c_char)
                            .offset(-(24 as ::core::ffi::c_ulong as isize))
                            as *mut sbuf
                    }) as *mut sbuf;
                } else {
                    ret = ({
                        let mut __mptr: *const list_head = (*(*c).last_match).node.prev;
                        (__mptr as *mut ::core::ffi::c_char)
                            .offset(-(24 as ::core::ffi::c_ulong as isize))
                            as *mut sbuf
                    }) as *mut sbuf;
                }
                ret
            }) as *mut sbuf;
        }
        if completions_match(c, sbuf_get((*c).last_match), (*c).partial) != 0 {
            return sbuf_get((*c).last_match);
        }
    }
    if (*c).last_match.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if direction == COMPLETION_NEXT {
        return completions_next_match(c);
    }
    return completions_prev_match(c);
}
