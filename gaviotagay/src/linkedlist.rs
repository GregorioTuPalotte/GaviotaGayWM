extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct list_head {
    pub next: *mut list_head,
    pub prev: *mut list_head,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn __list_add(
    mut new: *mut list_head,
    mut prev: *mut list_head,
    mut next: *mut list_head,
) {
    (*next).prev = new;
    (*new).next = next;
    (*new).prev = prev;
    (*prev).next = new;
}
#[no_mangle]
pub unsafe extern "C" fn list_add(mut new: *mut list_head, mut head: *mut list_head) {
    __list_add(new, head, (*head).next);
}
#[no_mangle]
pub unsafe extern "C" fn list_add_tail(mut new: *mut list_head, mut head: *mut list_head) {
    __list_add(new, (*head).prev, head);
}
#[no_mangle]
pub unsafe extern "C" fn __list_del(mut prev: *mut list_head, mut next: *mut list_head) {
    (*next).prev = prev;
    (*prev).next = next;
}
#[no_mangle]
pub unsafe extern "C" fn list_del(mut entry: *mut list_head) {
    __list_del((*entry).prev, (*entry).next);
}
#[no_mangle]
pub unsafe extern "C" fn list_del_init(mut entry: *mut list_head) {
    __list_del((*entry).prev, (*entry).next);
    (*entry).next = entry;
    (*entry).prev = entry;
}
#[no_mangle]
pub unsafe extern "C" fn list_move(mut list: *mut list_head, mut head: *mut list_head) {
    __list_del((*list).prev, (*list).next);
    list_add(list, head);
}
#[no_mangle]
pub unsafe extern "C" fn list_move_tail(mut list: *mut list_head, mut head: *mut list_head) {
    __list_del((*list).prev, (*list).next);
    list_add_tail(list, head);
}
#[no_mangle]
pub unsafe extern "C" fn list_empty(mut head: *mut list_head) -> ::core::ffi::c_int {
    return ((*head).next == head) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn __list_splice(mut list: *mut list_head, mut head: *mut list_head) {
    let mut first: *mut list_head = (*list).next;
    let mut last: *mut list_head = (*list).prev;
    let mut at: *mut list_head = (*head).next;
    (*first).prev = head;
    (*head).next = first;
    (*last).next = at;
    (*at).prev = last;
}
#[no_mangle]
pub unsafe extern "C" fn list_splice(mut list: *mut list_head, mut head: *mut list_head) {
    if list_empty(list) == 0 {
        __list_splice(list, head);
    }
}
#[no_mangle]
pub unsafe extern "C" fn list_splice_init(mut list: *mut list_head, mut head: *mut list_head) {
    if list_empty(list) == 0 {
        __list_splice(list, head);
        (*list).next = list;
        (*list).prev = list;
    }
}
#[no_mangle]
pub unsafe extern "C" fn list_size(mut list: *mut list_head) -> ::core::ffi::c_int {
    let mut cur: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    cur = (*list).next;
    while cur != list {
        i += 1;
        cur = (*cur).next;
    }
    return i;
}
unsafe extern "C" fn merge(
    mut priv_0: *mut ::core::ffi::c_void,
    mut cmp: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut list_head,
            *mut list_head,
        ) -> ::core::ffi::c_int,
    >,
    mut a: *mut list_head,
    mut b: *mut list_head,
) -> *mut list_head {
    let mut head: list_head = list_head {
        next: ::core::ptr::null_mut::<list_head>(),
        prev: ::core::ptr::null_mut::<list_head>(),
    };
    let mut tail: *mut list_head = &raw mut head;
    while !a.is_null() && !b.is_null() {
        if Some(cmp.expect("non-null function pointer")).expect("non-null function pointer")(
            priv_0, a, b,
        ) <= 0 as ::core::ffi::c_int
        {
            (*tail).next = a;
            a = (*a).next;
        } else {
            (*tail).next = b;
            b = (*b).next;
        }
        tail = (*tail).next;
    }
    (*tail).next = if !a.is_null() { a } else { b };
    return head.next;
}
unsafe extern "C" fn merge_and_restore_back_links(
    mut priv_0: *mut ::core::ffi::c_void,
    mut cmp: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut list_head,
            *mut list_head,
        ) -> ::core::ffi::c_int,
    >,
    mut head: *mut list_head,
    mut a: *mut list_head,
    mut b: *mut list_head,
) {
    let mut tail: *mut list_head = head;
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while !a.is_null() && !b.is_null() {
        if Some(cmp.expect("non-null function pointer")).expect("non-null function pointer")(
            priv_0, a, b,
        ) <= 0 as ::core::ffi::c_int
        {
            (*tail).next = a;
            (*a).prev = tail;
            a = (*a).next;
        } else {
            (*tail).next = b;
            (*b).prev = tail;
            b = (*b).next;
        }
        tail = (*tail).next;
    }
    (*tail).next = if !a.is_null() { a } else { b };
    loop {
        count = count.wrapping_add(1);
        if count == 0 {
            Some(cmp.expect("non-null function pointer")).expect("non-null function pointer")(
                priv_0,
                (*tail).next,
                (*tail).next,
            );
        }
        (*(*tail).next).prev = tail;
        tail = (*tail).next;
        if (*tail).next.is_null() {
            break;
        }
    }
    (*tail).next = head;
    (*head).prev = tail;
}
#[no_mangle]
pub unsafe extern "C" fn list_sort(
    mut priv_0: *mut ::core::ffi::c_void,
    mut head: *mut list_head,
    mut cmp: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut list_head,
            *mut list_head,
        ) -> ::core::ffi::c_int,
    >,
) {
    let mut part: [*mut list_head; 21] = [::core::ptr::null_mut::<list_head>(); 21];
    let mut lev: ::core::ffi::c_int = 0;
    let mut max_lev: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    if list_empty(head) != 0 {
        return;
    }
    memset(
        &raw mut part as *mut *mut list_head as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut list_head; 21]>() as size_t,
    );
    (*(*head).prev).next = ::core::ptr::null_mut::<list_head>();
    list = (*head).next;
    while !list.is_null() {
        let mut cur: *mut list_head = list;
        list = (*list).next;
        (*cur).next = ::core::ptr::null_mut::<list_head>();
        lev = 0 as ::core::ffi::c_int;
        while !part[lev as usize].is_null() {
            cur = merge(priv_0, cmp, part[lev as usize], cur);
            part[lev as usize] = ::core::ptr::null_mut::<list_head>();
            lev += 1;
        }
        if lev > max_lev {
            if lev as usize
                >= (::core::mem::size_of::<[*mut list_head; 21]>() as usize)
                    .wrapping_div(::core::mem::size_of::<*mut list_head>() as usize)
                    .wrapping_sub(1 as usize)
            {
                lev -= 1;
            }
            max_lev = lev;
        }
        part[lev as usize] = cur;
    }
    lev = 0 as ::core::ffi::c_int;
    while lev < max_lev {
        if !part[lev as usize].is_null() {
            list = merge(priv_0, cmp, part[lev as usize], list);
        }
        lev += 1;
    }
    merge_and_restore_back_links(priv_0, cmp, head, part[max_lev as usize], list);
}
