extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type _XGC;
    pub type _XDisplay;
    pub type _XPrivate;
    pub type _XrmHashBucketRec;
    pub type _XOC;
    pub type _FcCharSet;
    pub type _FcPattern;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn sleep(__seconds: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn chdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn execl(
        __path: *const ::core::ffi::c_char,
        __arg: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _exit(__status: ::core::ffi::c_int) -> !;
    fn setpgid(__pid: __pid_t, __pgid: __pid_t) -> ::core::ffi::c_int;
    fn setsid() -> __pid_t;
    fn fork() -> __pid_t;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn waitpid(
        __pid: __pid_t,
        __stat_loc: *mut ::core::ffi::c_int,
        __options: ::core::ffi::c_int,
    ) -> __pid_t;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strtok_r(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
        __save_ptr: *mut *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn time(__timer: *mut time_t) -> time_t;
    fn ctime(__timer: *const time_t) -> *mut ::core::ffi::c_char;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn putenv(__string: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn setenv(
        __name: *const ::core::ffi::c_char,
        __value: *const ::core::ffi::c_char,
        __replace: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn unsetenv(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static mut stdout: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn feof(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn pclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn popen(
        __command: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn XCreateGC(_: *mut Display, _: Drawable, _: ::core::ffi::c_ulong, _: *mut XGCValues) -> GC;
    fn XCreateWindow(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: *mut Visual,
        _: ::core::ffi::c_ulong,
        _: *mut XSetWindowAttributes,
    ) -> Window;
    fn XStringToKeysym(_: *const ::core::ffi::c_char) -> KeySym;
    fn XSetErrorHandler(_: XErrorHandler) -> XErrorHandler;
    fn XAllocNamedColor(
        _: *mut Display,
        _: Colormap,
        _: *const ::core::ffi::c_char,
        _: *mut XColor,
        _: *mut XColor,
    ) -> ::core::ffi::c_int;
    fn XClearWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XDestroyWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XFreeGC(_: *mut Display, _: GC) -> ::core::ffi::c_int;
    fn XGetWindowAttributes(
        _: *mut Display,
        _: Window,
        _: *mut XWindowAttributes,
    ) -> ::core::ffi::c_int;
    fn XGrabKeyboard(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: Time,
    ) -> ::core::ffi::c_int;
    fn XGrabPointer(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: Window,
        _: Cursor,
        _: Time,
    ) -> ::core::ffi::c_int;
    fn XInstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XKeysymToKeycode(_: *mut Display, _: KeySym) -> KeyCode;
    fn XKillClient(_: *mut Display, _: XID) -> ::core::ffi::c_int;
    fn XMapRaised(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XMapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XQueryPointer(
        _: *mut Display,
        _: Window,
        _: *mut Window,
        _: *mut Window,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XQueryTree(
        _: *mut Display,
        _: Window,
        _: *mut Window,
        _: *mut Window,
        _: *mut *mut Window,
        _: *mut ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XSelectInput(_: *mut Display, _: Window, _: ::core::ffi::c_long) -> ::core::ffi::c_int;
    fn XSendEvent(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_long,
        _: *mut XEvent,
    ) -> ::core::ffi::c_int;
    fn XSetWindowBackground(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_int;
    fn XSetWindowBorder(_: *mut Display, _: Window, _: ::core::ffi::c_ulong) -> ::core::ffi::c_int;
    fn XSetWindowBorderWidth(
        _: *mut Display,
        _: Window,
        _: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn XSync(_: *mut Display, _: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XUngrabKeyboard(_: *mut Display, _: Time) -> ::core::ffi::c_int;
    fn XUngrabPointer(_: *mut Display, _: Time) -> ::core::ffi::c_int;
    fn XUninstallColormap(_: *mut Display, _: Colormap) -> ::core::ffi::c_int;
    fn XUnmapWindow(_: *mut Display, _: Window) -> ::core::ffi::c_int;
    fn XWarpPointer(
        _: *mut Display,
        _: Window,
        _: Window,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_uint,
        _: ::core::ffi::c_int,
        _: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn open(
        __file: *const ::core::ffi::c_char,
        __oflag: ::core::ffi::c_int,
        ...
    ) -> ::core::ffi::c_int;
    fn list_size(list: *mut list_head) -> ::core::ffi::c_int;
    fn list_empty(head: *mut list_head) -> ::core::ffi::c_int;
    fn list_del(entry: *mut list_head);
    fn list_add_tail(new: *mut list_head, head: *mut list_head);
    fn list_add(new: *mut list_head, head: *mut list_head);
    fn numset_release(ns: *mut numset, n: ::core::ffi::c_int);
    fn numset_request(ns: *mut numset) -> ::core::ffi::c_int;
    fn numset_add_num(ns: *mut numset, n: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn XftColorAllocName(
        dpy_0: *mut Display,
        visual: *const Visual,
        cmap: Colormap,
        name: *const ::core::ffi::c_char,
        result: *mut XftColor,
    ) -> ::core::ffi::c_int;
    fn XftFontOpenName(
        dpy_0: *mut Display,
        screen: ::core::ffi::c_int,
        name: *const ::core::ffi::c_char,
    ) -> *mut XftFont;
    fn XftFontClose(dpy_0: *mut Display, pub_0: *mut XftFont);
    static mut rp_groups: list_head;
    static mut rp_have_xrandr: ::core::ffi::c_int;
    static mut rp_current_group: *mut rp_group;
    static mut rp_children: list_head;
    static mut defaults: rp_defaults;
    static mut prefix_key: rp_key;
    static mut rp_mapped_window: list_head;
    static mut rp_unmapped_window: list_head;
    static mut rp_screens: list_head;
    static mut rp_current_screen: *mut rp_screen;
    static mut rp_glob_screen: rp_global_screen;
    static mut dpy: *mut Display;
    static mut wm_protocols: Atom;
    static mut wm_delete: Atom;
    static mut ignore_badwindow: ::core::ffi::c_int;
    static mut kill_signalled: ::core::ffi::c_int;
    static mut hup_signalled: ::core::ffi::c_int;
    static mut rp_exec_newwm: *mut ::core::ffi::c_char;
    static mut rp_honour_transient_raise: ::core::ffi::c_int;
    static mut rp_honour_normal_raise: ::core::ffi::c_int;
    static mut rp_honour_transient_map: ::core::ffi::c_int;
    static mut rp_honour_normal_map: ::core::ffi::c_int;
    static mut rp_title_changed_hook: list_head;
    static mut rp_hook_db: [rp_hook_db_entry; 0];
    fn set_window_focus(window: Window);
    fn set_selection(txt: *mut ::core::ffi::c_char);
    fn get_selection() -> *mut ::core::ffi::c_char;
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
    fn clear_unmanaged_list();
    fn list_unmanaged_windows() -> *mut ::core::ffi::c_char;
    fn add_unmanaged_window(name: *mut ::core::ffi::c_char);
    fn unmanage(w: *mut rp_window);
    fn get_state(win: *mut rp_window) -> ::core::ffi::c_long;
    fn map_window(win: *mut rp_window);
    fn maximize(win: *mut rp_window);
    fn force_maximize(win: *mut rp_window);
    fn ungrab_keys_all_wins();
    fn grab_keys_all_wins();
    fn hide_window(win: *mut rp_window);
    fn unhide_window(win: *mut rp_window);
    fn withdraw_window(win: *mut rp_window);
    fn sbuf_new(initsz: size_t) -> *mut sbuf;
    fn sbuf_free(b: *mut sbuf);
    fn sbuf_free_struct(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_concat(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_nconcat(
        b: *mut sbuf,
        str: *const ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn sbuf_copy(b: *mut sbuf, str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sbuf_clear(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_get(b: *mut sbuf) -> *mut ::core::ffi::c_char;
    fn sbuf_printf(b: *mut sbuf, fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn sbuf_printf_concat(
        b: *mut sbuf,
        fmt: *mut ::core::ffi::c_char,
        ...
    ) -> *mut ::core::ffi::c_char;
    fn sbuf_chop(b: *mut sbuf);
    fn add_to_window_list(s: *mut rp_screen, w: Window) -> *mut rp_window;
    fn find_window_in_list(w: Window, list: *mut list_head) -> *mut rp_window;
    fn set_active_window(win: *mut rp_window);
    fn goto_window(win: *mut rp_window);
    fn window_name(win: *mut rp_window) -> *mut ::core::ffi::c_char;
    fn find_window_name(
        name: *mut ::core::ffi::c_char,
        exact_match: ::core::ffi::c_int,
    ) -> *mut rp_window;
    fn find_window_number(n: ::core::ffi::c_int) -> *mut rp_window;
    fn get_window_list(
        fmt: *mut ::core::ffi::c_char,
        delim: *mut ::core::ffi::c_char,
        buffer: *mut sbuf,
        mark_start: *mut ::core::ffi::c_int,
        mark_end: *mut ::core::ffi::c_int,
    );
    fn win_get_frame(win: *mut rp_window) -> *mut rp_frame;
    fn set_active_window_force(win: *mut rp_window);
    fn update_window_names(s: *mut rp_screen, fmt: *mut ::core::ffi::c_char);
    fn update_group_names(s: *mut rp_screen);
    fn update_bar(s: *mut rp_screen);
    fn show_bar(s: *mut rp_screen, fmt: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn show_group_bar(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn hide_bar(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn marked_message_printf(
        mark_start: ::core::ffi::c_int,
        mark_end: ::core::ffi::c_int,
        fmt: *mut ::core::ffi::c_char,
        ...
    );
    fn redraw_last_message();
    fn show_last_message();
    fn keysym_to_string(keysym: KeySym, modifier: ::core::ffi::c_uint) -> *mut ::core::ffi::c_char;
    fn get_input(
        prompt: *mut ::core::ffi::c_char,
        history_id: ::core::ffi::c_int,
        fn_0: completion_fn,
    ) -> *mut ::core::ffi::c_char;
    fn get_more_input(
        prompt: *mut ::core::ffi::c_char,
        preinput: *mut ::core::ffi::c_char,
        history_id: ::core::ffi::c_int,
        style: completion_styles,
        fn_0: completion_fn,
    ) -> *mut ::core::ffi::c_char;
    fn read_any_key();
    fn read_single_key(
        keysym: *mut KeySym,
        modifiers: *mut ::core::ffi::c_uint,
        keysym_name: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn read_key(
        keysym: *mut KeySym,
        modifiers: *mut ::core::ffi::c_uint,
        keysym_name: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn x11_mask_to_rp_mask(mask: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn rp_mask_to_x11_mask(mask: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn set_frames_window(frame: *mut rp_frame, win: *mut rp_window) -> *mut rp_window;
    fn cleanup_frame(frame: *mut rp_frame);
    fn maximize_all_windows_in_frame(frame: *mut rp_frame);
    fn h_split_frame(frame: *mut rp_frame, pixels: ::core::ffi::c_int);
    fn v_split_frame(frame: *mut rp_frame, pixels: ::core::ffi::c_int);
    fn remove_all_splits();
    fn resize_shrink_to_window(frame: *mut rp_frame);
    fn resize_frame_horizontally(frame: *mut rp_frame, diff: ::core::ffi::c_int);
    fn resize_frame_vertically(frame: *mut rp_frame, diff: ::core::ffi::c_int);
    fn remove_frame(frame: *mut rp_frame);
    fn find_windows_frame(win: *mut rp_window) -> *mut rp_frame;
    fn num_frames(s: *mut rp_screen) -> ::core::ffi::c_int;
    fn find_frame_next(frame: *mut rp_frame) -> *mut rp_frame;
    fn find_frame_prev(frame: *mut rp_frame) -> *mut rp_frame;
    fn current_window() -> *mut rp_window;
    fn set_active_frame(frame: *mut rp_frame, force_indicator: ::core::ffi::c_int);
    fn exchange_with_frame(cur: *mut rp_frame, frame: *mut rp_frame);
    fn blank_frame(frame: *mut rp_frame);
    fn show_frame_indicator(force: ::core::ffi::c_int);
    fn hide_frame_indicator();
    fn show_frame_message(msg: *mut ::core::ffi::c_char);
    fn find_frame_right(frame: *mut rp_frame) -> *mut rp_frame;
    fn find_frame_left(frame: *mut rp_frame) -> *mut rp_frame;
    fn find_frame_down(frame: *mut rp_frame) -> *mut rp_frame;
    fn find_frame_up(frame: *mut rp_frame) -> *mut rp_frame;
    fn find_last_frame() -> *mut rp_frame;
    fn find_frame_number(num: ::core::ffi::c_int) -> *mut rp_frame;
    fn current_frame() -> *mut rp_frame;
    fn frame_dump(frame: *mut rp_frame, screen: *mut rp_screen) -> *mut ::core::ffi::c_char;
    fn frame_read(str: *mut ::core::ffi::c_char, screen: *mut rp_screen) -> *mut rp_frame;
    fn frames_screen(_: *mut rp_frame) -> *mut rp_screen;
    fn screen_copy_frameset(s: *mut rp_screen) -> *mut list_head;
    fn screen_restore_frameset(s: *mut rp_screen, head: *mut list_head);
    fn screen_free_nums(s: *mut rp_screen);
    fn frameset_free(head: *mut list_head);
    fn screen_get_frame(s: *mut rp_screen, frame_num: ::core::ffi::c_int) -> *mut rp_frame;
    fn screen_find_frame_by_frame(s: *mut rp_screen, f: *mut rp_frame) -> *mut rp_frame;
    fn activate_screen(s: *mut rp_screen);
    fn deactivate_screen(s: *mut rp_screen);
    fn screen_dump(screen: *mut rp_screen) -> *mut ::core::ffi::c_char;
    fn screen_count() -> ::core::ffi::c_int;
    fn screen_next() -> *mut rp_screen;
    fn screen_prev() -> *mut rp_screen;
    fn screen_number(number: ::core::ffi::c_int) -> *mut rp_screen;
    fn group_resort_window(g: *mut rp_group, w: *mut rp_window_elem);
    fn group_delete_group(g: *mut rp_group) -> ::core::ffi::c_int;
    fn group_get_numset() -> *mut numset;
    fn get_group_list(
        delim: *mut ::core::ffi::c_char,
        buffer: *mut sbuf,
        mark_start: *mut ::core::ffi::c_int,
        mark_end: *mut ::core::ffi::c_int,
    );
    fn group_prev_window(g: *mut rp_group, win: *mut rp_window) -> *mut rp_window;
    fn group_next_window(g: *mut rp_group, win: *mut rp_window) -> *mut rp_window;
    fn groups_find_group_by_name(
        s: *mut ::core::ffi::c_char,
        exact_match: ::core::ffi::c_int,
    ) -> *mut rp_group;
    fn groups_find_group_by_number(n: ::core::ffi::c_int) -> *mut rp_group;
    fn groups_find_group_by_window(win: *mut rp_window) -> *mut rp_group;
    fn group_last_window(g: *mut rp_group, screen: *mut rp_screen) -> *mut rp_window;
    fn group_prev_group() -> *mut rp_group;
    fn group_next_group() -> *mut rp_group;
    fn group_last_group() -> *mut rp_group;
    fn group_resort_group(g: *mut rp_group);
    fn group_add_new_group(name: *mut ::core::ffi::c_char) -> *mut rp_group;
    fn group_rename(g: *mut rp_group, name: *mut ::core::ffi::c_char);
    fn group_find_window(list: *mut list_head, win: *mut rp_window) -> *mut rp_window_elem;
    fn group_find_window_by_number(
        g: *mut rp_group,
        num: ::core::ffi::c_int,
    ) -> *mut rp_window_elem;
    fn group_move_window(to: *mut rp_group, win: *mut rp_window);
    fn groups_merge(from: *mut rp_group, to: *mut rp_group);
    fn set_current_group(g: *mut rp_group);
    fn group_last_window_by_class(
        g: *mut rp_group,
        class: *mut ::core::ffi::c_char,
    ) -> *mut rp_window;
    fn group_last_window_by_class_complement(
        g: *mut rp_group,
        class: *mut ::core::ffi::c_char,
    ) -> *mut rp_window;
    fn history_add(_: ::core::ffi::c_int, item: *const ::core::ffi::c_char);
    fn hook_run(hook: *mut list_head);
    fn hook_remove(hook: *mut list_head, s: *mut sbuf);
    fn hook_add(hook: *mut list_head, s: *mut sbuf);
    fn hook_lookup(s: *mut ::core::ffi::c_char) -> *mut list_head;
    fn format_string(
        fmt: *mut ::core::ffi::c_char,
        win_elem: *mut rp_window_elem,
        buffer: *mut sbuf,
    );
    fn set_close_on_exec(fd: ::core::ffi::c_int);
    fn get_homedir() -> *const ::core::ffi::c_char;
    fn read_rc_file(file: *mut FILE);
    fn xmalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn xrealloc(ptr: *mut ::core::ffi::c_void, size: size_t) -> *mut ::core::ffi::c_void;
    fn xstrdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn xsprintf(fmt: *mut ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn xvsprintf(
        fmt: *mut ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> *mut ::core::ffi::c_char;
    fn check_child_procs();
    fn chld_handler(signum: ::core::ffi::c_int);
    fn set_sig_handler(
        sig: ::core::ffi::c_int,
        action: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    );
    fn ioctl(__fd: ::core::ffi::c_int, __request: ::core::ffi::c_ulong, ...) -> ::core::ffi::c_int;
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
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type size_t = usize;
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
pub type time_t = __time_t;
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
pub type __gnuc_va_list = __builtin_va_list;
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
pub type va_list = __gnuc_va_list;
pub type XID = ::core::ffi::c_ulong;
pub type Atom = ::core::ffi::c_ulong;
pub type VisualID = ::core::ffi::c_ulong;
pub type Time = ::core::ffi::c_ulong;
pub type Window = XID;
pub type Drawable = XID;
pub type Font = XID;
pub type Pixmap = XID;
pub type Cursor = XID;
pub type Colormap = XID;
pub type KeySym = XID;
pub type KeyCode = ::core::ffi::c_uchar;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct XGCValues {
    pub function: ::core::ffi::c_int,
    pub plane_mask: ::core::ffi::c_ulong,
    pub foreground: ::core::ffi::c_ulong,
    pub background: ::core::ffi::c_ulong,
    pub line_width: ::core::ffi::c_int,
    pub line_style: ::core::ffi::c_int,
    pub cap_style: ::core::ffi::c_int,
    pub join_style: ::core::ffi::c_int,
    pub fill_style: ::core::ffi::c_int,
    pub fill_rule: ::core::ffi::c_int,
    pub arc_mode: ::core::ffi::c_int,
    pub tile: Pixmap,
    pub stipple: Pixmap,
    pub ts_x_origin: ::core::ffi::c_int,
    pub ts_y_origin: ::core::ffi::c_int,
    pub font: Font,
    pub subwindow_mode: ::core::ffi::c_int,
    pub graphics_exposures: ::core::ffi::c_int,
    pub clip_x_origin: ::core::ffi::c_int,
    pub clip_y_origin: ::core::ffi::c_int,
    pub clip_mask: Pixmap,
    pub dash_offset: ::core::ffi::c_int,
    pub dashes: ::core::ffi::c_char,
}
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
pub struct XSetWindowAttributes {
    pub background_pixmap: Pixmap,
    pub background_pixel: ::core::ffi::c_ulong,
    pub border_pixmap: Pixmap,
    pub border_pixel: ::core::ffi::c_ulong,
    pub bit_gravity: ::core::ffi::c_int,
    pub win_gravity: ::core::ffi::c_int,
    pub backing_store: ::core::ffi::c_int,
    pub backing_planes: ::core::ffi::c_ulong,
    pub backing_pixel: ::core::ffi::c_ulong,
    pub save_under: ::core::ffi::c_int,
    pub event_mask: ::core::ffi::c_long,
    pub do_not_propagate_mask: ::core::ffi::c_long,
    pub override_redirect: ::core::ffi::c_int,
    pub colormap: Colormap,
    pub cursor: Cursor,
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
pub struct XColor {
    pub pixel: ::core::ffi::c_ulong,
    pub red: ::core::ffi::c_ushort,
    pub green: ::core::ffi::c_ushort,
    pub blue: ::core::ffi::c_ushort,
    pub flags: ::core::ffi::c_char,
    pub pad: ::core::ffi::c_char,
}
pub type Display = _XDisplay;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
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
pub type _XPrivDisplay = *mut C2RustUnnamed_0;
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
    pub data: C2RustUnnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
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
pub type XErrorHandler =
    Option<unsafe extern "C" fn(*mut Display, *mut XErrorEvent) -> ::core::ffi::c_int>;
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
    pub min_aspect: C2RustUnnamed_2,
    pub max_aspect: C2RustUnnamed_2,
    pub base_width: ::core::ffi::c_int,
    pub base_height: ::core::ffi::c_int,
    pub win_gravity: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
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
pub struct rp_global_screen {
    pub root: Window,
    pub fg_color: ::core::ffi::c_ulong,
    pub bg_color: ::core::ffi::c_ulong,
    pub fw_color: ::core::ffi::c_ulong,
    pub bw_color: ::core::ffi::c_ulong,
    pub numset: *mut numset,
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
pub type completion_styles = ::core::ffi::c_uint;
pub const SUBSTRING: completion_styles = 1;
pub const BASIC: completion_styles = 0;
pub type completion_fn = Option<unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rp_frame_undo {
    pub frames: *mut ::core::ffi::c_char,
    pub screen: *mut rp_screen,
    pub node: list_head,
}
pub const arg_STRING: argtype = 2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cmdarg {
    pub type_0: ::core::ffi::c_int,
    pub string: *mut ::core::ffi::c_char,
    pub arg: arg_union,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union arg_union {
    pub frame: *mut rp_frame,
    pub number: ::core::ffi::c_int,
    pub fnumber: ::core::ffi::c_float,
    pub win: *mut rp_window,
    pub keymap: *mut rp_keymap,
    pub group: *mut rp_group,
    pub hook: *mut list_head,
    pub variable: *mut set_var,
    pub key: *mut rp_key,
    pub gravity: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct set_var {
    pub var: *mut ::core::ffi::c_char,
    pub set_fn: Option<unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret>,
    pub nargs: ::core::ffi::c_int,
    pub args: *mut argspec,
    pub node: list_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct argspec {
    pub type_0: ::core::ffi::c_int,
    pub prompt: *mut ::core::ffi::c_char,
}
pub const arg_GRAVITY: argtype = 9;
pub const arg_REST: argtype = 0;
pub const arg_NUMBER: argtype = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct user_command {
    pub name: *mut ::core::ffi::c_char,
    pub func: Option<unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret>,
    pub args: *mut argspec,
    pub num_args: ::core::ffi::c_int,
    pub ni_required_args: ::core::ffi::c_int,
    pub i_required_args: ::core::ffi::c_int,
    pub node: list_head,
}
pub const arg_RAW: argtype = 13;
pub const hist_PROMPT: C2RustUnnamed_3 = 11;
pub const arg_KEYMAP: argtype = 7;
pub const arg_SHELLCMD: argtype = 6;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct alias_t {
    pub name: *mut ::core::ffi::c_char,
    pub alias: *mut ::core::ffi::c_char,
}
pub const arg_VARIABLE: argtype = 12;
pub const arg_HOOK: argtype = 11;
pub const arg_GROUP: argtype = 10;
pub const arg_COMMAND: argtype = 5;
pub const arg_FRAME: argtype = 3;
pub const arg_WINDOW: argtype = 4;
pub const arg_KEY: argtype = 8;
pub const hist_VARIABLE: C2RustUnnamed_3 = 10;
pub const hist_HOOK: C2RustUnnamed_3 = 9;
pub const hist_GROUP: C2RustUnnamed_3 = 8;
pub const hist_WINDOW: C2RustUnnamed_3 = 6;
pub const hist_COMMAND: C2RustUnnamed_3 = 1;
pub const hist_SHELLCMD: C2RustUnnamed_3 = 2;
pub const hist_GRAVITY: C2RustUnnamed_3 = 7;
pub const hist_OTHER: C2RustUnnamed_3 = 12;
pub const hist_KEY: C2RustUnnamed_3 = 5;
pub const hist_KEYMAP: C2RustUnnamed_3 = 4;
pub const hist_SELECT: C2RustUnnamed_3 = 3;
pub const RESIZE_END: resize_action = 7;
pub type resize_action = ::core::ffi::c_uint;
pub const RESIZE_ABORT: resize_action = 6;
pub const RESIZE_TO_WINDOW: resize_action = 5;
pub const RESIZE_HSHRINK: resize_action = 4;
pub const RESIZE_HGROW: resize_action = 3;
pub const RESIZE_VSHRINK: resize_action = 2;
pub const RESIZE_VGROW: resize_action = 1;
pub const RESIZE_UNKNOWN: resize_action = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct resize_binding {
    pub key: rp_key,
    pub action: resize_action,
}
pub type C2RustUnnamed_3 = ::core::ffi::c_uint;
pub const hist_COUNT: C2RustUnnamed_3 = 13;
pub const hist_NONE: C2RustUnnamed_3 = 0;
pub type argtype = ::core::ffi::c_uint;
pub const SIG_DFL: __sighandler_t = None;
pub const SIGCHLD: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const LONG_MIN: ::core::ffi::c_long = -__LONG_MAX__ - 1 as ::core::ffi::c_long;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const X_ChangeWindowAttributes: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const EXIT_FAILURE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const None_0: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const CopyFromParent: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const CurrentTime: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const NoSymbol: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
pub const KeyPressMask: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 0 as ::core::ffi::c_int;
pub const StructureNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 17 as ::core::ffi::c_int;
pub const SubstructureNotifyMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 19 as ::core::ffi::c_int;
pub const SubstructureRedirectMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 20 as ::core::ffi::c_int;
pub const PropertyChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 22 as ::core::ffi::c_int;
pub const ColormapChangeMask: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 23 as ::core::ffi::c_int;
pub const KeyPress: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ClientMessage: ::core::ffi::c_int = 33 as ::core::ffi::c_int;
pub const GrabModeAsync: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BadValue: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const BadAccess: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const CWBackPixel: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 1 as ::core::ffi::c_int;
pub const CWBorderPixel: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 3 as ::core::ffi::c_int;
pub const CWOverrideRedirect: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 9 as ::core::ffi::c_int;
pub const NorthWestGravity: ::core::ffi::c_int = 1;
pub const NorthGravity: ::core::ffi::c_int = 2;
pub const NorthEastGravity: ::core::ffi::c_int = 3;
pub const WestGravity: ::core::ffi::c_int = 4;
pub const CenterGravity: ::core::ffi::c_int = 5;
pub const EastGravity: ::core::ffi::c_int = 6;
pub const SouthWestGravity: ::core::ffi::c_int = 7;
pub const SouthGravity: ::core::ffi::c_int = 8;
pub const SouthEastGravity: ::core::ffi::c_int = 9;
pub const IsUnmapped: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IsViewable: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const GXcopy: ::core::ffi::c_int = 0x3 as ::core::ffi::c_int;
pub const IncludeInferiors: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const GCFunction: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 0 as ::core::ffi::c_int;
pub const GCForeground: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 2 as ::core::ffi::c_int;
pub const GCBackground: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 3 as ::core::ffi::c_int;
pub const GCLineWidth: ::core::ffi::c_long = (1 as ::core::ffi::c_long) << 4 as ::core::ffi::c_int;
pub const GCSubwindowMode: ::core::ffi::c_long =
    (1 as ::core::ffi::c_long) << 15 as ::core::ffi::c_int;
pub const O_RDONLY: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const True: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const False: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const KEY_PREFIX: ::core::ffi::c_int = XK_t;
pub const MODIFIER_PREFIX: ::core::ffi::c_int = RP_CONTROL_MASK;
pub const INPUT_ABORT_KEY: ::core::ffi::c_int = XK_g;
pub const INPUT_ABORT_MODIFIER: ::core::ffi::c_int = RP_CONTROL_MASK;
pub const RESIZE_VGROW_KEY: ::core::ffi::c_int = XK_n;
pub const RESIZE_VGROW_MODIFIER: ::core::ffi::c_int = RP_CONTROL_MASK;
pub const RESIZE_VSHRINK_KEY: ::core::ffi::c_int = XK_p;
pub const RESIZE_VSHRINK_MODIFIER: ::core::ffi::c_int = RP_CONTROL_MASK;
pub const RESIZE_HGROW_KEY: ::core::ffi::c_int = XK_f;
pub const RESIZE_HGROW_MODIFIER: ::core::ffi::c_int = RP_CONTROL_MASK;
pub const RESIZE_HSHRINK_KEY: ::core::ffi::c_int = XK_b;
pub const RESIZE_HSHRINK_MODIFIER: ::core::ffi::c_int = RP_CONTROL_MASK;
pub const RESIZE_SHRINK_TO_WINDOW_KEY: ::core::ffi::c_int = XK_s;
pub const RESIZE_SHRINK_TO_WINDOW_MODIFIER: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const RESIZE_END_KEY: ::core::ffi::c_int = XK_Return;
pub const RESIZE_END_MODIFIER: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MAX_ALIAS_RECURSIVE_DEPTH: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const MAX_LINK_DEPTH: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const ROOT_KEYMAP: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"root\0") };
pub const XK_Tab: ::core::ffi::c_int = 0xff09 as ::core::ffi::c_int;
pub const XK_Return: ::core::ffi::c_int = 0xff0d as ::core::ffi::c_int;
pub const XK_Escape: ::core::ffi::c_int = 0xff1b as ::core::ffi::c_int;
pub const XK_Left: ::core::ffi::c_int = 0xff51 as ::core::ffi::c_int;
pub const XK_Up: ::core::ffi::c_int = 0xff52 as ::core::ffi::c_int;
pub const XK_Right: ::core::ffi::c_int = 0xff53 as ::core::ffi::c_int;
pub const XK_Down: ::core::ffi::c_int = 0xff54 as ::core::ffi::c_int;
pub const XK_space: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const XK_exclam: ::core::ffi::c_int = 0x21 as ::core::ffi::c_int;
pub const XK_quoteright: ::core::ffi::c_int = 0x27 as ::core::ffi::c_int;
pub const XK_minus: ::core::ffi::c_int = 0x2d as ::core::ffi::c_int;
pub const XK_0: ::core::ffi::c_int = 0x30 as ::core::ffi::c_int;
pub const XK_1: ::core::ffi::c_int = 0x31 as ::core::ffi::c_int;
pub const XK_2: ::core::ffi::c_int = 0x32 as ::core::ffi::c_int;
pub const XK_3: ::core::ffi::c_int = 0x33 as ::core::ffi::c_int;
pub const XK_4: ::core::ffi::c_int = 0x34 as ::core::ffi::c_int;
pub const XK_5: ::core::ffi::c_int = 0x35 as ::core::ffi::c_int;
pub const XK_6: ::core::ffi::c_int = 0x36 as ::core::ffi::c_int;
pub const XK_7: ::core::ffi::c_int = 0x37 as ::core::ffi::c_int;
pub const XK_8: ::core::ffi::c_int = 0x38 as ::core::ffi::c_int;
pub const XK_9: ::core::ffi::c_int = 0x39 as ::core::ffi::c_int;
pub const XK_colon: ::core::ffi::c_int = 0x3a as ::core::ffi::c_int;
pub const XK_question: ::core::ffi::c_int = 0x3f as ::core::ffi::c_int;
pub const XK_A: ::core::ffi::c_int = 0x41 as ::core::ffi::c_int;
pub const XK_F: ::core::ffi::c_int = 0x46 as ::core::ffi::c_int;
pub const XK_K: ::core::ffi::c_int = 0x4b as ::core::ffi::c_int;
pub const XK_N: ::core::ffi::c_int = 0x4e as ::core::ffi::c_int;
pub const XK_P: ::core::ffi::c_int = 0x50 as ::core::ffi::c_int;
pub const XK_Q: ::core::ffi::c_int = 0x51 as ::core::ffi::c_int;
pub const XK_R: ::core::ffi::c_int = 0x52 as ::core::ffi::c_int;
pub const XK_S: ::core::ffi::c_int = 0x53 as ::core::ffi::c_int;
pub const XK_U: ::core::ffi::c_int = 0x55 as ::core::ffi::c_int;
pub const XK_V: ::core::ffi::c_int = 0x56 as ::core::ffi::c_int;
pub const XK_underscore: ::core::ffi::c_int = 0x5f as ::core::ffi::c_int;
pub const XK_a: ::core::ffi::c_int = 0x61 as ::core::ffi::c_int;
pub const XK_b: ::core::ffi::c_int = 0x62 as ::core::ffi::c_int;
pub const XK_c: ::core::ffi::c_int = 0x63 as ::core::ffi::c_int;
pub const XK_f: ::core::ffi::c_int = 0x66 as ::core::ffi::c_int;
pub const XK_g: ::core::ffi::c_int = 0x67 as ::core::ffi::c_int;
pub const XK_h: ::core::ffi::c_int = 0x68 as ::core::ffi::c_int;
pub const XK_i: ::core::ffi::c_int = 0x69 as ::core::ffi::c_int;
pub const XK_j: ::core::ffi::c_int = 0x6a as ::core::ffi::c_int;
pub const XK_k: ::core::ffi::c_int = 0x6b as ::core::ffi::c_int;
pub const XK_l: ::core::ffi::c_int = 0x6c as ::core::ffi::c_int;
pub const XK_m: ::core::ffi::c_int = 0x6d as ::core::ffi::c_int;
pub const XK_n: ::core::ffi::c_int = 0x6e as ::core::ffi::c_int;
pub const XK_p: ::core::ffi::c_int = 0x70 as ::core::ffi::c_int;
pub const XK_r: ::core::ffi::c_int = 0x72 as ::core::ffi::c_int;
pub const XK_s: ::core::ffi::c_int = 0x73 as ::core::ffi::c_int;
pub const XK_t: ::core::ffi::c_int = 0x74 as ::core::ffi::c_int;
pub const XK_u: ::core::ffi::c_int = 0x75 as ::core::ffi::c_int;
pub const XK_v: ::core::ffi::c_int = 0x76 as ::core::ffi::c_int;
pub const XK_w: ::core::ffi::c_int = 0x77 as ::core::ffi::c_int;
pub const XK_x: ::core::ffi::c_int = 0x78 as ::core::ffi::c_int;
pub const MESSAGE_NO_OTHER_WINDOW: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"No other window\0") };
pub const MESSAGE_NO_OTHER_FRAME: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"No other frame\0") };
pub const MESSAGE_NO_MANAGED_WINDOWS: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"No managed windows\0")
};
pub const MESSAGE_UNKNOWN_COMMAND: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"unknown command '%s'\0")
};
pub const MESSAGE_PROMPT_SWITCH_TO_WINDOW: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"Switch to window: \0")
};
pub const MESSAGE_PROMPT_COMMAND: [::core::ffi::c_char; 2] =
    unsafe { ::core::mem::transmute::<[u8; 2], [::core::ffi::c_char; 2]>(*b":\0") };
pub const NormalState: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const IconicState: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const TIOCNOTTY: ::core::ffi::c_int = 0x5422 as ::core::ffi::c_int;
pub const RP_SHIFT_MASK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const RP_CONTROL_MASK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const RP_META_MASK: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const RP_ALT_MASK: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const RP_SUPER_MASK: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const RP_HYPER_MASK: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const RET_SUCCESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const RET_FAILURE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EMPTY: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const STYLE_ROW: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STYLE_COLUMN: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WIN_NAME_TITLE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const WIN_NAME_RES_CLASS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const WIN_NAME_RES_NAME: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const GROUP_DELETE_GROUP_OK: ::core::ffi::c_int = 0;
pub const GROUP_DELETE_GROUP_NONEMPTY: ::core::ffi::c_int = 1;
pub const GROUP_DELETE_LAST_GROUP: ::core::ffi::c_int = 2;
pub const STYLE_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut user_commands: list_head = unsafe {
    list_head {
        next: &raw const user_commands as *mut list_head,
        prev: &raw const user_commands as *mut list_head,
    }
};
static mut rp_keymaps: list_head = unsafe {
    list_head {
        next: &raw const rp_keymaps as *mut list_head,
        prev: &raw const rp_keymaps as *mut list_head,
    }
};
static mut set_vars: list_head = unsafe {
    list_head {
        next: &raw const set_vars as *mut list_head,
        prev: &raw const set_vars as *mut list_head,
    }
};
static mut rp_frame_undos: list_head = unsafe {
    list_head {
        next: &raw const rp_frame_undos as *mut list_head,
        prev: &raw const rp_frame_undos as *mut list_head,
    }
};
static mut rp_frame_redos: list_head = unsafe {
    list_head {
        next: &raw const rp_frame_redos as *mut list_head,
        prev: &raw const rp_frame_redos as *mut list_head,
    }
};
static mut alias_list: *mut alias_t = ::core::ptr::null::<alias_t>() as *mut alias_t;
static mut alias_list_size: ::core::ffi::c_int = 0;
static mut alias_list_last: ::core::ffi::c_int = 0;
static mut invalid_negative_arg: [::core::ffi::c_char; 26] = unsafe {
    ::core::mem::transmute::<[u8; 26], [::core::ffi::c_char; 26]>(*b"invalid negative argument\0")
};
unsafe extern "C" fn add_set_var(
    mut name: *mut ::core::ffi::c_char,
    mut fn_0: Option<unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret>,
    mut nargs: ::core::ffi::c_int,
    mut args: ...
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut var: *mut set_var = ::core::ptr::null_mut::<set_var>();
    let mut va: ::core::ffi::VaListImpl;
    var = xmalloc(::core::mem::size_of::<set_var>() as size_t) as *mut set_var;
    (*var).var = name;
    (*var).set_fn = fn_0;
    (*var).nargs = nargs;
    (*var).args =
        xmalloc((::core::mem::size_of::<argspec>() as size_t).wrapping_mul(nargs as size_t))
            as *mut argspec;
    va = args.clone();
    i = 0 as ::core::ffi::c_int;
    while i < nargs {
        let ref mut fresh0 = (*(*var).args.offset(i as isize)).prompt;
        *fresh0 = va.arg::<*mut ::core::ffi::c_char>();
        (*(*var).args.offset(i as isize)).type_0 = va.arg::<::core::ffi::c_int>();
        i += 1;
    }
    list_add_tail(&raw mut (*var).node, &raw mut set_vars);
}
unsafe extern "C" fn set_var_free(mut var: *mut set_var) {
    if var.is_null() {
        return;
    }
    free((*var).args as *mut ::core::ffi::c_void);
    free(var as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn init_set_vars() {
    add_set_var(
        b"barborder\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_barborder as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"bargravity\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_bargravity as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_GRAVITY as ::core::ffi::c_int,
    );
    add_set_var(
        b"barinpadding\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_barinpadding as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"barpadding\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_barpadding as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        2 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"bgcolor\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_bgcolor as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"border\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_border as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"bwcolor\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_bwcolor as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"fgcolor\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_fgcolor as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"font\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_font as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"framefmt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_framefmt as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_set_var(
        b"framemsgwait\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_framemsgwait as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"framesels\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_framesels as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"fwcolor\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_fwcolor as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"historycompaction\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        Some(set_historycompaction as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"historyexpansion\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        Some(set_historyexpansion as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"historysize\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_historysize as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"infofmt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_infofmt as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_set_var(
        b"inputwidth\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_inputwidth as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"maxsizegravity\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_maxsizegravity as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_GRAVITY as ::core::ffi::c_int,
    );
    add_set_var(
        b"maxundos\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_maxundos as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"msgwait\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_msgwait as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"padding\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_padding as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        4 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"resizeunit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_resizeunit as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"rudeness\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_rudeness as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"startupmessage\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_startupmessage as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"topkmap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_topkmap as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"transgravity\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_transgravity as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_GRAVITY as ::core::ffi::c_int,
    );
    add_set_var(
        b"waitcursor\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_waitcursor as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"warp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_warp as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_set_var(
        b"winfmt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_winfmt as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_set_var(
        b"wingravity\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_wingravity as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_GRAVITY as ::core::ffi::c_int,
    );
    add_set_var(
        b"winliststyle\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_winliststyle as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_set_var(
        b"winname\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(set_winname as unsafe extern "C" fn(*mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn add_command(
    mut name: *mut ::core::ffi::c_char,
    mut fn_0: Option<unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret>,
    mut nargs: ::core::ffi::c_int,
    mut i_nrequired: ::core::ffi::c_int,
    mut ni_nrequired: ::core::ffi::c_int,
    mut args: ...
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cmd: *mut user_command = ::core::ptr::null_mut::<user_command>();
    let mut va: ::core::ffi::VaListImpl;
    cmd = xmalloc(::core::mem::size_of::<user_command>() as size_t) as *mut user_command;
    (*cmd).name = name;
    (*cmd).func = fn_0;
    (*cmd).num_args = nargs;
    (*cmd).ni_required_args = ni_nrequired;
    (*cmd).i_required_args = i_nrequired;
    (*cmd).args = (if nargs != 0 {
        xmalloc((nargs as size_t).wrapping_mul(::core::mem::size_of::<argspec>() as size_t))
    } else {
        NULL
    }) as *mut argspec;
    va = args.clone();
    i = 0 as ::core::ffi::c_int;
    while i < nargs {
        let ref mut fresh1 = (*(*cmd).args.offset(i as isize)).prompt;
        *fresh1 = va.arg::<*mut ::core::ffi::c_char>();
        (*(*cmd).args.offset(i as isize)).type_0 = va.arg::<::core::ffi::c_int>();
        i += 1;
    }
    list_add(&raw mut (*cmd).node, &raw mut user_commands);
}
unsafe extern "C" fn user_command_free(mut cmd: *mut user_command) {
    if cmd.is_null() {
        return;
    }
    free((*cmd).args as *mut ::core::ffi::c_void);
    free(cmd as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn init_user_commands() {
    add_command(
        b"abort\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_abort as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"addhook\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_addhook
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"Hook: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_HOOK as ::core::ffi::c_int,
        b"Command: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_COMMAND as ::core::ffi::c_int,
    );
    add_command(
        b"alias\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_alias as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"Alias: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
        b"Command: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_COMMAND as ::core::ffi::c_int,
    );
    add_command(
        b"banish\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_banish as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"chdir\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_chdir as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Dir: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"clrunmanaged\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_clrunmanaged
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"colon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_colon as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"curframe\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_curframe
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"definekey\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_definekey
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEYMAP as ::core::ffi::c_int,
        b"Key: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEY as ::core::ffi::c_int,
        b"Command: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_COMMAND as ::core::ffi::c_int,
    );
    add_command(
        b"undefinekey\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_undefinekey
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEYMAP as ::core::ffi::c_int,
        b"Key: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEY as ::core::ffi::c_int,
    );
    add_command(
        b"delete\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_delete as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"delkmap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_delkmap
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEYMAP as ::core::ffi::c_int,
    );
    add_command(
        b"echo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_echo as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Echo: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_RAW as ::core::ffi::c_int,
    );
    add_command(
        b"escape\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_escape as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Key: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEY as ::core::ffi::c_int,
    );
    add_command(
        b"exec\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_exec as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"/bin/sh -c \0" as *const u8 as *const ::core::ffi::c_char,
        arg_SHELLCMD as ::core::ffi::c_int,
    );
    add_command(
        b"execa\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_execa as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"/bin/sh -c \0" as *const u8 as *const ::core::ffi::c_char,
        arg_SHELLCMD as ::core::ffi::c_int,
    );
    add_command(
        b"execf\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_execf as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"frame to execute in:\0" as *const u8 as *const ::core::ffi::c_char,
        arg_FRAME as ::core::ffi::c_int,
        b"/bin/sh -c \0" as *const u8 as *const ::core::ffi::c_char,
        arg_SHELLCMD as ::core::ffi::c_int,
    );
    add_command(
        b"fdump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_fdump as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"focus\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_next_frame
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"focusprev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_prev_frame
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"focusdown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_focusdown
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"exchangeup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_exchangeup
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"exchangedown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_exchangedown
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"exchangeleft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_exchangeleft
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"exchangeright\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_exchangeright
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"swap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_swap as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"destination frame: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_FRAME as ::core::ffi::c_int,
        b"source frame: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_FRAME as ::core::ffi::c_int,
    );
    add_command(
        b"focuslast\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_focuslast
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"focusleft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_focusleft
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"focusright\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_focusright
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"focusup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_focusup
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"frestore\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_frestore
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Frames: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"fselect\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_fselect
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_FRAME as ::core::ffi::c_int,
    );
    add_command(
        b"gdelete\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gdelete
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Group:\0" as *const u8 as *const ::core::ffi::c_char,
        arg_GROUP as ::core::ffi::c_int,
    );
    add_command(
        b"getenv\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_getenv as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Variable: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"gmerge\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gmerge as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Group: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_GROUP as ::core::ffi::c_int,
    );
    add_command(
        b"gmove\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gmove as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Group: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_GROUP as ::core::ffi::c_int,
    );
    add_command(
        b"gnew\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_gnew as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Name: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"gnewbg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gnewbg as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Name: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"gnumber\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gnumber
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Number: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"Number: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"grename\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_grename
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Change group name to: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"gnext\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gnext as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"gprev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gprev as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"gother\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gother as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"gravity\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gravity
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Gravity: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_GRAVITY as ::core::ffi::c_int,
    );
    add_command(
        b"groups\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_groups as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"gselect\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_gselect
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Group: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_GROUP as ::core::ffi::c_int,
    );
    add_command(
        b"help\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_help as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEYMAP as ::core::ffi::c_int,
    );
    add_command(
        b"hsplit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_h_split
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Split: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"info\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_info as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Format: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"kill\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_kill as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"lastmsg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_lastmsg
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"license\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_license
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"link\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_link as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Key: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEYMAP as ::core::ffi::c_int,
    );
    add_command(
        b"listhook\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_listhook
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Hook: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_HOOK as ::core::ffi::c_int,
    );
    add_command(
        b"meta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_meta as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"key: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEY as ::core::ffi::c_int,
    );
    add_command(
        b"msgwait\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_msgwait
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"newkmap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_newkmap
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"newwm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_newwm as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Switch to wm: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"next\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_next as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"nextscreen\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_nextscreen
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"number\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_number as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Number: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"Number: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"only\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_only as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"other\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_other as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"prev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_prev as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"prevscreen\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_prevscreen
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"quit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_quit as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"ratinfo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_ratinfo
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"ratrelinfo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_ratrelinfo
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"banishrel\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_banishrel
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"ratwarp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_ratwarp
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"X: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"Y: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"ratrelwarp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_ratrelwarp
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"X: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"Y: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"ratclick\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_ratclick
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Button: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"rathold\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_rathold
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"State: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
        b"Button: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"readkey\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_readkey
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEYMAP as ::core::ffi::c_int,
    );
    add_command(
        b"redisplay\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_redisplay
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"remhook\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_remhook
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"Hook: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_HOOK as ::core::ffi::c_int,
        b"Command: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_COMMAND as ::core::ffi::c_int,
    );
    add_command(
        b"remove\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_remove as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"resize\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_resize as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"restart\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_restart
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"rudeness\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_rudeness
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Rudeness: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"select\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_select as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Select window: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"set\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_set as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_VARIABLE as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"setenv\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_setenv as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        b"Variable: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
        b"Value: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"shrink\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_shrink as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"sfrestore\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_sfrestore
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Frames: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"source\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_source as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"File: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"sselect\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_sselect
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Screen: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"startup_message\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_startup_message
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Startup message: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"time\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_time as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_rename as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Set window's title to: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"tmpwm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_tmpwm as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Tmp wm: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"unalias\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_unalias
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Alias: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"unmanage\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_unmanage
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Unmanage: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"unsetenv\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_unsetenv
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Variable: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"verbexec\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_verbexec
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"/bin/sh -c \0" as *const u8 as *const ::core::ffi::c_char,
        arg_SHELLCMD as ::core::ffi::c_int,
    );
    add_command(
        b"version\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_version
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"vsplit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_v_split
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Split: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"warp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_warp as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Warp State: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_STRING as ::core::ffi::c_int,
    );
    add_command(
        b"windows\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_windows
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"cnext\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_cnext as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"cother\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_cother as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"cprev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_cprev as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"dedicate\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_dedicate
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_NUMBER as ::core::ffi::c_int,
    );
    add_command(
        b"describekey\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_describekey
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Keymap: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_KEYMAP as ::core::ffi::c_int,
    );
    add_command(
        b"inext\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_inext as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"iother\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_iother as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"iprev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_iprev as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"prompt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_prompt as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        arg_REST as ::core::ffi::c_int,
    );
    add_command(
        b"sdump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_sdump as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"sfdump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_sfdump as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"undo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_undo as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"redo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(cmd_redo as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"putsel\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_putsel as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        b"Text: \0" as *const u8 as *const ::core::ffi::c_char,
        arg_RAW as ::core::ffi::c_int,
    );
    add_command(
        b"getsel\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_getsel as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    add_command(
        b"commands\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Some(
            cmd_commands
                as unsafe extern "C" fn(::core::ffi::c_int, *mut *mut cmdarg) -> *mut cmdret,
        ),
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    init_set_vars();
}
unsafe extern "C" fn clear_frame_redos() {
    let mut cur: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = rp_frame_redos.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame_undo
    }) as *mut rp_frame_undo;
    tmp = (*iter).next;
    while iter != &raw mut rp_frame_redos {
        free((*cur).frames as *mut ::core::ffi::c_void);
        list_del(&raw mut (*cur).node);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame_undo
        }) as *mut rp_frame_undo;
        tmp = (*iter).next;
    }
}
unsafe extern "C" fn del_frame_undo(mut u: *mut rp_frame_undo) {
    if u.is_null() {
        return;
    }
    free((*u).frames as *mut ::core::ffi::c_void);
    list_del(&raw mut (*u).node);
    free(u as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn clear_frame_undos() {
    while list_size(&raw mut rp_frame_undos) > 0 as ::core::ffi::c_int {
        let mut cur: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
        cur = ({
            let mut __mptr: *const list_head = rp_frame_undos.prev;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame_undo
        }) as *mut rp_frame_undo;
        if &raw mut (*cur).node == &raw mut rp_frame_undos {
            cur = ::core::ptr::null_mut::<rp_frame_undo>();
        }
        del_frame_undo(cur);
    }
}
unsafe extern "C" fn push_frame_undo(mut screen: *mut rp_screen) {
    let mut cur: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
    if list_size(&raw mut rp_frame_undos) > defaults.maxundos {
        cur = ({
            let mut __mptr: *const list_head = rp_frame_undos.prev;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame_undo
        }) as *mut rp_frame_undo;
        if &raw mut (*cur).node == &raw mut rp_frame_undos {
            cur = ::core::ptr::null_mut::<rp_frame_undo>();
        }
        del_frame_undo(cur);
    }
    cur = xmalloc(::core::mem::size_of::<rp_frame_undo>() as size_t) as *mut rp_frame_undo;
    (*cur).frames = fdump(screen);
    (*cur).screen = screen;
    list_add(&raw mut (*cur).node, &raw mut rp_frame_undos);
    clear_frame_redos();
}
unsafe extern "C" fn pop_frame_list(
    mut undo_list: *mut list_head,
    mut redo_list: *mut list_head,
) -> *mut rp_frame_undo {
    let mut screen: *mut rp_screen = rp_current_screen;
    let mut first: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
    let mut new: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
    first = ({
        let mut __mptr: *const list_head = (*undo_list).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame_undo
    }) as *mut rp_frame_undo;
    if &raw mut (*first).node == undo_list {
        first = ::core::ptr::null_mut::<rp_frame_undo>();
    }
    if first.is_null() {
        return ::core::ptr::null_mut::<rp_frame_undo>();
    }
    new = xmalloc(::core::mem::size_of::<rp_frame_undo>() as size_t) as *mut rp_frame_undo;
    (*new).frames = fdump(screen);
    (*new).screen = screen;
    list_add(&raw mut (*new).node, redo_list);
    list_del(&raw mut (*first).node);
    return first;
}
unsafe extern "C" fn pop_frame_undo() -> *mut rp_frame_undo {
    return pop_frame_list(&raw mut rp_frame_undos, &raw mut rp_frame_redos);
}
unsafe extern "C" fn pop_frame_redo() -> *mut rp_frame_undo {
    return pop_frame_list(&raw mut rp_frame_redos, &raw mut rp_frame_undos);
}
#[no_mangle]
pub unsafe extern "C" fn find_keybinding_by_action(
    mut action: *mut ::core::ffi::c_char,
    mut map: *mut rp_keymap,
) -> *mut rp_action {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*map).actions_last {
        if strcmp((*(*map).actions.offset(i as isize)).data, action) == 0 {
            return (*map).actions.offset(i as isize) as *mut rp_action;
        }
        i += 1;
    }
    return ::core::ptr::null_mut::<rp_action>();
}
#[no_mangle]
pub unsafe extern "C" fn find_keybinding(
    mut keysym: KeySym,
    mut state: ::core::ffi::c_uint,
    mut map: *mut rp_keymap,
) -> *mut rp_action {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*map).actions_last {
        if (*(*map).actions.offset(i as isize)).key == keysym
            && (*(*map).actions.offset(i as isize)).state == state
        {
            return (*map).actions.offset(i as isize) as *mut rp_action;
        }
        i += 1;
    }
    return ::core::ptr::null_mut::<rp_action>();
}
unsafe extern "C" fn find_command_by_keydesc(
    mut desc: *mut ::core::ffi::c_char,
    mut map: *mut rp_keymap,
) -> *mut ::core::ffi::c_char {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut keysym_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    while i < (*map).actions_last {
        keysym_name = keysym_to_string(
            (*(*map).actions.offset(i as isize)).key,
            (*(*map).actions.offset(i as isize)).state,
        );
        if strcmp(keysym_name, desc) == 0 {
            free(keysym_name as *mut ::core::ffi::c_void);
            return (*(*map).actions.offset(i as isize)).data;
        }
        free(keysym_name as *mut ::core::ffi::c_void);
        i += 1;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn resolve_command_from_keydesc(
    mut desc: *mut ::core::ffi::c_char,
    mut depth: ::core::ffi::c_int,
    mut map: *mut rp_keymap,
) -> *mut ::core::ffi::c_char {
    let mut cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    c = find_command_by_keydesc(desc, map);
    if c.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if strncmp(
        c,
        b"link\0" as *const u8 as *const ::core::ffi::c_char,
        4 as size_t,
    ) != 0
        || depth > MAX_LINK_DEPTH
    {
        return c;
    }
    cmd = resolve_command_from_keydesc(
        c.offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        depth + 1 as ::core::ffi::c_int,
        map,
    );
    return if !cmd.is_null() { cmd } else { c };
}
unsafe extern "C" fn add_keybinding(
    mut keysym: KeySym,
    mut state: ::core::ffi::c_int,
    mut cmd: *mut ::core::ffi::c_char,
    mut map: *mut rp_keymap,
) {
    if (*map).actions_last >= (*map).actions_size {
        (*map).actions_size *= 2 as ::core::ffi::c_int;
        (*map).actions = xrealloc(
            (*map).actions as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<rp_action>() as size_t)
                .wrapping_mul((*map).actions_size as size_t),
        ) as *mut rp_action;
    }
    (*(*map).actions.offset((*map).actions_last as isize)).key = keysym;
    (*(*map).actions.offset((*map).actions_last as isize)).state = state as ::core::ffi::c_uint;
    let ref mut fresh7 = (*(*map).actions.offset((*map).actions_last as isize)).data;
    *fresh7 = xstrdup(cmd);
    (*map).actions_last += 1;
}
unsafe extern "C" fn replace_keybinding(
    mut key_action: *mut rp_action,
    mut newcmd: *mut ::core::ffi::c_char,
) {
    free((*key_action).data as *mut ::core::ffi::c_void);
    (*key_action).data = xstrdup(newcmd);
}
unsafe extern "C" fn remove_keybinding(
    mut keysym: KeySym,
    mut state: ::core::ffi::c_uint,
    mut map: *mut rp_keymap,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut found: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < (*map).actions_last {
        if (*(*map).actions.offset(i as isize)).key == keysym
            && (*(*map).actions.offset(i as isize)).state == state
        {
            found = i;
            break;
        } else {
            i += 1;
        }
    }
    if found >= 0 as ::core::ffi::c_int {
        free((*(*map).actions.offset(found as isize)).data as *mut ::core::ffi::c_void);
        memmove(
            (*map).actions.offset(found as isize) as *mut rp_action as *mut ::core::ffi::c_void,
            (*map)
                .actions
                .offset((found + 1 as ::core::ffi::c_int) as isize) as *mut rp_action
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<rp_action>() as size_t)
                .wrapping_mul(((*map).actions_last - found - 1 as ::core::ffi::c_int) as size_t),
        );
        (*map).actions_last -= 1;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn keymap_new(mut name: *mut ::core::ffi::c_char) -> *mut rp_keymap {
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    if name.is_null() {
        return ::core::ptr::null_mut::<rp_keymap>();
    }
    map = xmalloc(::core::mem::size_of::<rp_keymap>() as size_t) as *mut rp_keymap;
    (*map).name = xstrdup(name);
    (*map).actions_size = 1 as ::core::ffi::c_int;
    (*map).actions = xmalloc(
        (::core::mem::size_of::<rp_action>() as size_t).wrapping_mul((*map).actions_size as size_t),
    ) as *mut rp_action;
    (*map).actions_last = 0 as ::core::ffi::c_int;
    return map;
}
#[no_mangle]
pub unsafe extern "C" fn find_keymap(mut name: *mut ::core::ffi::c_char) -> *mut rp_keymap {
    let mut cur: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    cur = ({
        let mut __mptr: *const list_head = rp_keymaps.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut rp_keymap
    }) as *mut rp_keymap;
    while &raw mut (*cur).node != &raw mut rp_keymaps {
        if strcmp(name, (*cur).name) == 0 {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut rp_keymap
        }) as *mut rp_keymap;
    }
    return ::core::ptr::null_mut::<rp_keymap>();
}
unsafe extern "C" fn find_alias_index(mut name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < alias_list_last {
        if strcmp(name, (*alias_list.offset(i as isize)).name) == 0 {
            return i;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn add_alias(
    mut name: *mut ::core::ffi::c_char,
    mut alias: *mut ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = find_alias_index(name);
    if i >= 0 as ::core::ffi::c_int {
        free((*alias_list.offset(i as isize)).alias as *mut ::core::ffi::c_void);
        let ref mut fresh8 = (*alias_list.offset(i as isize)).alias;
        *fresh8 = xstrdup(alias);
    } else {
        if alias_list_last >= alias_list_size {
            alias_list_size *= 2 as ::core::ffi::c_int;
            alias_list = xrealloc(
                alias_list as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<alias_t>() as size_t)
                    .wrapping_mul(alias_list_size as size_t),
            ) as *mut alias_t;
        }
        let ref mut fresh9 = (*alias_list.offset(alias_list_last as isize)).name;
        *fresh9 = xstrdup(name);
        let ref mut fresh10 = (*alias_list.offset(alias_list_last as isize)).alias;
        *fresh10 = xstrdup(alias);
        alias_list_last += 1;
    };
}
#[no_mangle]
pub unsafe extern "C" fn initialize_default_keybindings() {
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut top: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    map = keymap_new(ROOT_KEYMAP.as_ptr() as *mut ::core::ffi::c_char);
    list_add(&raw mut (*map).node, &raw mut rp_keymaps);
    top = keymap_new(defaults.top_kmap);
    list_add(&raw mut (*top).node, &raw mut rp_keymaps);
    alias_list_size = 5 as ::core::ffi::c_int;
    alias_list_last = 0 as ::core::ffi::c_int;
    alias_list = xmalloc(
        (::core::mem::size_of::<alias_t>() as size_t).wrapping_mul(alias_list_size as size_t),
    ) as *mut alias_t;
    prefix_key.sym = KEY_PREFIX as KeySym;
    prefix_key.state = MODIFIER_PREFIX as ::core::ffi::c_uint;
    add_keybinding(
        prefix_key.sym,
        prefix_key.state as ::core::ffi::c_int,
        b"readkey root\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        top,
    );
    add_keybinding(
        prefix_key.sym,
        prefix_key.state as ::core::ffi::c_int,
        b"other\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        prefix_key.sym,
        0 as ::core::ffi::c_int,
        b"meta\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_g as KeySym,
        RP_CONTROL_MASK,
        b"abort\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_0 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_1 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_2 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_3 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_4 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_5 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 5\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_6 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 6\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_7 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 7\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_8 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 8\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_9 as KeySym,
        0 as ::core::ffi::c_int,
        b"select 9\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_minus as KeySym,
        0 as ::core::ffi::c_int,
        b"select -\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_A as KeySym,
        0 as ::core::ffi::c_int,
        b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_A as KeySym,
        RP_CONTROL_MASK,
        b"title\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_K as KeySym,
        0 as ::core::ffi::c_int,
        b"kill\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_K as KeySym,
        RP_CONTROL_MASK,
        b"kill\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Return as KeySym,
        0 as ::core::ffi::c_int,
        b"next\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Return as KeySym,
        RP_CONTROL_MASK,
        b"next\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_a as KeySym,
        0 as ::core::ffi::c_int,
        b"time\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_a as KeySym,
        RP_CONTROL_MASK,
        b"time\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_b as KeySym,
        0 as ::core::ffi::c_int,
        b"banish\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_b as KeySym,
        RP_CONTROL_MASK,
        b"banish\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_c as KeySym,
        0 as ::core::ffi::c_int,
        b"exec xterm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_c as KeySym,
        RP_CONTROL_MASK,
        b"exec xterm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_colon as KeySym,
        0 as ::core::ffi::c_int,
        b"colon\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_exclam as KeySym,
        0 as ::core::ffi::c_int,
        b"exec\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_exclam as KeySym,
        RP_CONTROL_MASK,
        b"colon exec xterm -e \0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_i as KeySym,
        0 as ::core::ffi::c_int,
        b"info\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_i as KeySym,
        RP_CONTROL_MASK,
        b"info\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_k as KeySym,
        0 as ::core::ffi::c_int,
        b"delete\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_k as KeySym,
        RP_CONTROL_MASK,
        b"delete\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_l as KeySym,
        0 as ::core::ffi::c_int,
        b"redisplay\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_l as KeySym,
        RP_CONTROL_MASK,
        b"redisplay\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_m as KeySym,
        0 as ::core::ffi::c_int,
        b"lastmsg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_m as KeySym,
        RP_CONTROL_MASK,
        b"lastmsg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_n as KeySym,
        0 as ::core::ffi::c_int,
        b"next\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_n as KeySym,
        RP_CONTROL_MASK,
        b"next\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_p as KeySym,
        0 as ::core::ffi::c_int,
        b"prev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_p as KeySym,
        RP_CONTROL_MASK,
        b"prev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_quoteright as KeySym,
        0 as ::core::ffi::c_int,
        b"select\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_quoteright as KeySym,
        RP_CONTROL_MASK,
        b"select\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_space as KeySym,
        0 as ::core::ffi::c_int,
        b"next\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_space as KeySym,
        RP_CONTROL_MASK,
        b"next\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_v as KeySym,
        0 as ::core::ffi::c_int,
        b"version\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_v as KeySym,
        RP_CONTROL_MASK,
        b"version\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_V as KeySym,
        0 as ::core::ffi::c_int,
        b"license\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_V as KeySym,
        RP_CONTROL_MASK,
        b"license\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_w as KeySym,
        0 as ::core::ffi::c_int,
        b"windows\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_w as KeySym,
        RP_CONTROL_MASK,
        b"windows\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_s as KeySym,
        0 as ::core::ffi::c_int,
        b"split\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_s as KeySym,
        RP_CONTROL_MASK,
        b"split\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_S as KeySym,
        0 as ::core::ffi::c_int,
        b"hsplit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_S as KeySym,
        RP_CONTROL_MASK,
        b"hsplit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Tab as KeySym,
        0 as ::core::ffi::c_int,
        b"focus\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Tab as KeySym,
        RP_META_MASK,
        b"focuslast\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Left as KeySym,
        RP_CONTROL_MASK,
        b"exchangeleft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Right as KeySym,
        RP_CONTROL_MASK,
        b"exchangeright\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Up as KeySym,
        RP_CONTROL_MASK,
        b"exchangeup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Down as KeySym,
        RP_CONTROL_MASK,
        b"exchangedown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Left as KeySym,
        0 as ::core::ffi::c_int,
        b"focusleft\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Right as KeySym,
        0 as ::core::ffi::c_int,
        b"focusright\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Up as KeySym,
        0 as ::core::ffi::c_int,
        b"focusup\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Down as KeySym,
        0 as ::core::ffi::c_int,
        b"focusdown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_Q as KeySym,
        0 as ::core::ffi::c_int,
        b"only\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_R as KeySym,
        0 as ::core::ffi::c_int,
        b"remove\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_f as KeySym,
        0 as ::core::ffi::c_int,
        b"fselect\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_f as KeySym,
        RP_CONTROL_MASK,
        b"fselect\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_F as KeySym,
        0 as ::core::ffi::c_int,
        b"curframe\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_r as KeySym,
        0 as ::core::ffi::c_int,
        b"resize\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_r as KeySym,
        RP_CONTROL_MASK,
        b"resize\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_question as KeySym,
        0 as ::core::ffi::c_int,
        b"help root\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_underscore as KeySym,
        RP_CONTROL_MASK,
        b"undo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_u as KeySym,
        0 as ::core::ffi::c_int,
        b"undo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_u as KeySym,
        RP_CONTROL_MASK,
        b"undo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_U as KeySym,
        0 as ::core::ffi::c_int,
        b"redo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_x as KeySym,
        0 as ::core::ffi::c_int,
        b"swap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_x as KeySym,
        RP_CONTROL_MASK,
        b"swap\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_N as KeySym,
        0 as ::core::ffi::c_int,
        b"nextscreen\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_keybinding(
        XK_P as KeySym,
        0 as ::core::ffi::c_int,
        b"prevscreen\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        map,
    );
    add_alias(
        b"unbind\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"undefinekey root\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    add_alias(
        b"bind\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"definekey root\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    add_alias(
        b"split\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"vsplit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cmdret_new(
    mut success: ::core::ffi::c_int,
    mut fmt: *mut ::core::ffi::c_char,
    mut args: ...
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut ap: ::core::ffi::VaListImpl;
    ret = xmalloc(::core::mem::size_of::<cmdret>() as size_t) as *mut cmdret;
    (*ret).success = success;
    if !fmt.is_null() {
        ap = args.clone();
        (*ret).output = xvsprintf(fmt, ap.as_va_list());
    } else {
        (*ret).output = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn cmdret_free(mut ret: *mut cmdret) {
    free((*ret).output as *mut ::core::ffi::c_void);
    free(ret as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn keymap_free(mut map: *mut rp_keymap) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*map).actions_last {
        free((*(*map).actions.offset(i as isize)).data as *mut ::core::ffi::c_void);
        i += 1;
    }
    free((*map).actions as *mut ::core::ffi::c_void);
    free((*map).name as *mut ::core::ffi::c_void);
    free(map as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn free_keymaps() {
    let mut cur: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = rp_keymaps.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut rp_keymap
    }) as *mut rp_keymap;
    tmp = (*iter).next;
    while iter != &raw mut rp_keymaps {
        list_del(&raw mut (*cur).node);
        keymap_free(cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut rp_keymap
        }) as *mut rp_keymap;
        tmp = (*iter).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn free_aliases() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < alias_list_last {
        free((*alias_list.offset(i as isize)).name as *mut ::core::ffi::c_void);
        free((*alias_list.offset(i as isize)).alias as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(alias_list as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn free_user_commands() {
    let mut cur: *mut user_command = ::core::ptr::null_mut::<user_command>();
    let mut var: *mut set_var = ::core::ptr::null_mut::<set_var>();
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    iter = user_commands.next;
    cur = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(40 as ::core::ffi::c_ulong as isize))
            as *mut user_command
    }) as *mut user_command;
    tmp = (*iter).next;
    while iter != &raw mut user_commands {
        list_del(&raw mut (*cur).node);
        user_command_free(cur);
        iter = tmp;
        cur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(40 as ::core::ffi::c_ulong as isize))
                as *mut user_command
        }) as *mut user_command;
        tmp = (*iter).next;
    }
    iter = set_vars.next;
    var = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut set_var
    }) as *mut set_var;
    tmp = (*iter).next;
    while iter != &raw mut set_vars {
        list_del(&raw mut (*var).node);
        set_var_free(var);
        iter = tmp;
        var = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut set_var
        }) as *mut set_var;
        tmp = (*iter).next;
    }
}
unsafe extern "C" fn string_to_keysym(mut str: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut retval: ::core::ffi::c_int = 0;
    let mut keysym: ::core::ffi::c_int = 0;
    retval = sscanf(
        str,
        b"0x%x\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut keysym,
    );
    if retval == 0 || retval == EOF {
        keysym = XStringToKeysym(str) as ::core::ffi::c_int;
    }
    return keysym;
}
unsafe extern "C" fn parse_keydesc(
    mut keydesc: *mut ::core::ffi::c_char,
    mut key: *mut rp_key,
) -> *mut cmdret {
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut next_token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if keydesc.is_null() {
        return ::core::ptr::null_mut::<cmdret>();
    }
    (*key).state = 0 as ::core::ffi::c_uint;
    (*key).sym = 0 as KeySym;
    if strchr(keydesc, '-' as i32).is_null() {
        (*key).sym = string_to_keysym(keydesc) as KeySym;
        if (*key).sym == NoSymbol as KeySym {
            return cmdret_new(
                RET_FAILURE,
                b"parse_keydesc: Unknown key '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                keydesc,
            );
        }
    } else if *keydesc.offset(strlen(keydesc).wrapping_sub(1 as size_t) as isize)
        as ::core::ffi::c_int
        == '-' as i32
    {
        return cmdret_new(
            RET_FAILURE,
            b"parse_keydesc: Can't parse key '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            keydesc,
        );
    } else {
        let mut copy: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        copy = xstrdup(keydesc);
        token = strtok(copy, b"-\0" as *const u8 as *const ::core::ffi::c_char);
        if token.is_null() {
            free(copy as *mut ::core::ffi::c_void);
            return cmdret_new(
                RET_FAILURE,
                b"parse_keydesc: Can't parse key '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                keydesc,
            );
        }
        loop {
            next_token = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"-\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if next_token.is_null() {
                (*key).sym = string_to_keysym(token) as KeySym;
                if (*key).sym == NoSymbol as KeySym {
                    let mut ret: *mut cmdret = cmdret_new(
                        RET_FAILURE,
                        b"parse_keydesc: Unknown key '%s'\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        token,
                    );
                    free(copy as *mut ::core::ffi::c_void);
                    return ret;
                }
            } else if strcmp(token, b"C\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                (*key).state |= RP_CONTROL_MASK as ::core::ffi::c_uint;
            } else if strcmp(token, b"M\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                (*key).state |= RP_META_MASK as ::core::ffi::c_uint;
            } else if strcmp(token, b"A\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                (*key).state |= RP_ALT_MASK as ::core::ffi::c_uint;
            } else if strcmp(token, b"S\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                (*key).state |= RP_SHIFT_MASK as ::core::ffi::c_uint;
            } else if strcmp(token, b"s\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                (*key).state |= RP_SUPER_MASK as ::core::ffi::c_uint;
            } else if strcmp(token, b"H\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                (*key).state |= RP_HYPER_MASK as ::core::ffi::c_uint;
            } else {
                free(copy as *mut ::core::ffi::c_void);
                return cmdret_new(
                    RET_FAILURE,
                    b"parse_keydesc: Unknown modifier '%s'\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    token,
                );
            }
            token = next_token;
            if next_token.is_null() {
                break;
            }
        }
        free(copy as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null_mut::<cmdret>();
}
unsafe extern "C" fn grab_rat() {
    XGrabPointer(
        dpy,
        (*rp_current_screen).root,
        True,
        0 as ::core::ffi::c_uint,
        GrabModeAsync,
        GrabModeAsync,
        None_0 as Window,
        (*rp_current_screen).rat,
        CurrentTime as Time,
    );
}
unsafe extern "C" fn ungrab_rat() {
    XUngrabPointer(dpy, CurrentTime as Time);
}
unsafe extern "C" fn cmd_unmanage(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() && interactive == 0 {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        let mut s: *mut ::core::ffi::c_char = list_unmanaged_windows();
        if !s.is_null() {
            ret = cmdret_new(
                RET_SUCCESS,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                s,
            );
        } else {
            ret = cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
        }
        free(s as *mut ::core::ffi::c_void);
        return ret;
    }
    if !(*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        add_unmanaged_window((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"unmanage: at least one argument required\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_clrunmanaged(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    clear_unmanaged_list();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_undefinekey(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut key: *mut rp_key = ::core::ptr::null_mut::<rp_key>();
    map = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.keymap;
    key = (**args.offset(1 as ::core::ffi::c_int as isize)).arg.key;
    if map == find_keymap(defaults.top_kmap) {
        ungrab_keys_all_wins();
    }
    if remove_keybinding((*key).sym, (*key).state, map) == 0 {
        ret = cmdret_new(
            RET_FAILURE,
            b"undefinekey: key '%s' is not bound\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(1 as ::core::ffi::c_int as isize)).string,
        );
    }
    if map == find_keymap(defaults.top_kmap) {
        grab_keys_all_wins();
    }
    XSync(dpy, False);
    if !ret.is_null() {
        return ret;
    } else {
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    };
}
unsafe extern "C" fn cmd_definekey(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut key: *mut rp_key = ::core::ptr::null_mut::<rp_key>();
    let mut cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut key_action: *mut rp_action = ::core::ptr::null_mut::<rp_action>();
    map = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.keymap;
    key = (**args.offset(1 as ::core::ffi::c_int as isize)).arg.key;
    cmd = (**args.offset(2 as ::core::ffi::c_int as isize)).string;
    if map == find_keymap(defaults.top_kmap) {
        ungrab_keys_all_wins();
    }
    key_action = find_keybinding((*key).sym, (*key).state, map);
    if !key_action.is_null() {
        replace_keybinding(key_action, cmd);
    } else {
        add_keybinding((*key).sym, (*key).state as ::core::ffi::c_int, cmd, map);
    }
    if map == find_keymap(defaults.top_kmap) {
        grab_keys_all_wins();
    }
    XSync(dpy, False);
    if !ret.is_null() {
        return ret;
    } else {
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    };
}
unsafe extern "C" fn cmd_source(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut fileptr: *mut FILE = ::core::ptr::null_mut::<FILE>();
    fileptr = fopen(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fileptr.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"source: %s : %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            strerror(*__errno_location()),
        );
    } else {
        set_close_on_exec(fileno(fileptr));
        read_rc_file(fileptr);
        fclose(fileptr);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_meta(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ev: XEvent = _XEvent { type_0: 0 };
    memset(
        &raw mut ev as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<XEvent>() as size_t,
    );
    ev.xkey.time = CurrentTime as Time;
    if current_window().is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    ev.xkey.type_0 = KeyPress;
    ev.xkey.display = dpy;
    ev.xkey.window = (*current_window()).w;
    if !(*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        let mut key: rp_key = rp_key { sym: 0, state: 0 };
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        ret = parse_keydesc(
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            &raw mut key,
        );
        if !ret.is_null() {
            return ret;
        }
        ev.xkey.state = rp_mask_to_x11_mask(key.state);
        ev.xkey.keycode = XKeysymToKeycode(dpy, key.sym) as ::core::ffi::c_uint;
        if ev.xkey.keycode as ::core::ffi::c_long == NoSymbol {
            return cmdret_new(
                RET_FAILURE,
                b"meta: Couldn't convert keysym to keycode\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
    } else {
        ev.xkey.state = rp_mask_to_x11_mask(prefix_key.state);
        ev.xkey.keycode = XKeysymToKeycode(dpy, prefix_key.sym) as ::core::ffi::c_uint;
    }
    XSendEvent(dpy, (*current_window()).w, False, KeyPressMask, &raw mut ev);
    XSync(dpy, False);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_prev(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    win = group_prev_window(rp_current_group, cur);
    if !win.is_null() {
        set_active_window(win);
    } else if !cur.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_OTHER_WINDOW.as_ptr(),
        );
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_MANAGED_WINDOWS.as_ptr(),
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_prev_frame(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_prev(current_frame());
    if frame.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_OTHER_FRAME.as_ptr(),
        );
    } else {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_next(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    win = group_next_window(rp_current_group, cur);
    if !win.is_null() {
        set_active_window(win);
    } else if !cur.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_OTHER_WINDOW.as_ptr(),
        );
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_MANAGED_WINDOWS.as_ptr(),
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_next_frame(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_next(current_frame());
    if frame.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_OTHER_FRAME.as_ptr(),
        );
    } else {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_other(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut w: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    w = group_last_window(rp_current_group, rp_current_screen);
    if w.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_OTHER_WINDOW.as_ptr(),
        );
    } else {
        set_active_window_force(w);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn string_to_positive_int(
    mut str: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ep: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut lval: ::core::ffi::c_long = 0;
    *__errno_location() = 0 as ::core::ffi::c_int;
    lval = strtol(str, &raw mut ep, 10 as ::core::ffi::c_int);
    if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
        || *ep as ::core::ffi::c_int != '\0' as i32
    {
        return -(1 as ::core::ffi::c_int);
    }
    if *__errno_location() == ERANGE && (lval == LONG_MAX || lval == LONG_MIN)
        || (lval > INT_MAX as ::core::ffi::c_long || lval < 0 as ::core::ffi::c_long)
    {
        return -(1 as ::core::ffi::c_int);
    }
    return lval as ::core::ffi::c_int;
}
unsafe extern "C" fn trivial_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    list = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*list).next = list;
    (*list).prev = list;
    return list;
}
unsafe extern "C" fn keymap_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut cur: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    list = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*list).next = list;
    (*list).prev = list;
    cur = ({
        let mut __mptr: *const list_head = rp_keymaps.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut rp_keymap
    }) as *mut rp_keymap;
    while &raw mut (*cur).node != &raw mut rp_keymaps {
        let mut name: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        name = sbuf_new(0 as size_t);
        sbuf_copy(name, (*cur).name);
        list_add_tail(&raw mut (*name).node, list);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut rp_keymap
        }) as *mut rp_keymap;
    }
    return list;
}
unsafe extern "C" fn window_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut cur: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    list = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*list).next = list;
    (*list).prev = list;
    cur = ({
        let mut __mptr: *const list_head = (*rp_current_group).mapped_windows.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut rp_window_elem
    }) as *mut rp_window_elem;
    while &raw mut (*cur).node != &raw mut (*rp_current_group).mapped_windows {
        let mut name: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        name = sbuf_new(0 as size_t);
        sbuf_copy(name, window_name((*cur).win));
        list_add_tail(&raw mut (*name).node, list);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_window_elem
        }) as *mut rp_window_elem;
    }
    return list;
}
unsafe extern "C" fn cmd_select(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut n: ::core::ffi::c_int = 0;
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        str = get_more_input(
            MESSAGE_PROMPT_SWITCH_TO_WINDOW.as_ptr() as *mut ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            hist_SELECT as ::core::ffi::c_int,
            SUBSTRING,
            Some(
                window_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    } else {
        str = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    }
    if str.is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    if strlen(str) > 0 as size_t {
        if strlen(str) == 1 as size_t
            && *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '-' as i32
        {
            blank_frame(current_frame());
            ret = cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
        } else {
            n = string_to_positive_int(str);
            if n >= 0 as ::core::ffi::c_int {
                let mut elem: *mut rp_window_elem =
                    group_find_window_by_number(rp_current_group, n);
                if !elem.is_null() {
                    goto_window((*elem).win);
                    ret = cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
                } else if interactive != 0 {
                    show_bar(rp_current_screen, defaults.window_fmt);
                    ret = cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
                } else {
                    ret = cmdret_new(
                        RET_FAILURE,
                        b"select: unknown window number '%d'\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        n,
                    );
                }
            } else {
                let mut win: *mut rp_window = find_window_name(str, 1 as ::core::ffi::c_int);
                if win.is_null() {
                    win = find_window_name(str, 0 as ::core::ffi::c_int);
                }
                if !win.is_null() {
                    goto_window(win);
                    ret = cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
                } else {
                    ret = cmdret_new(
                        RET_FAILURE,
                        b"select: unknown window '%s'\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        str,
                    );
                }
            }
        }
    } else {
        ret = cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    free(str as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn cmd_rename(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if current_window().is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    free((*current_window()).user_name as *mut ::core::ffi::c_void);
    let ref mut fresh4 = (*current_window()).user_name;
    *fresh4 = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    (*current_window()).named = 1 as ::core::ffi::c_int;
    hook_run(&raw mut rp_title_changed_hook);
    update_window_names(rp_current_screen, defaults.window_fmt);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_delete(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ev: XEvent = _XEvent { type_0: 0 };
    let mut status: ::core::ffi::c_int = 0;
    if current_window().is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    ev.xclient.type_0 = ClientMessage;
    ev.xclient.window = (*current_window()).w;
    ev.xclient.message_type = wm_protocols;
    ev.xclient.format = 32 as ::core::ffi::c_int;
    ev.xclient.data.l[0 as ::core::ffi::c_int as usize] = wm_delete as ::core::ffi::c_long;
    ev.xclient.data.l[1 as ::core::ffi::c_int as usize] = CurrentTime;
    status = XSendEvent(
        dpy,
        (*current_window()).w,
        False,
        0 as ::core::ffi::c_long,
        &raw mut ev,
    );
    status == 0 as ::core::ffi::c_int;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_kill(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if current_window().is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    if XKillClient(dpy, (*current_window()).w as XID) == BadValue {
        return cmdret_new(
            RET_FAILURE,
            b"kill failed (got BadValue, this may be a bug)\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    } else {
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    };
}
unsafe extern "C" fn cmd_version(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    return cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ratpoison 1.4.9\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn frame_selector(mut n: ::core::ffi::c_uint) -> *mut ::core::ffi::c_char {
    if (n as size_t) < strlen(defaults.frame_selectors) {
        return xsprintf(
            b" %c \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            *defaults.frame_selectors.offset(n as isize) as ::core::ffi::c_int,
        );
    } else {
        return xsprintf(
            b" %d \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            n,
        );
    };
}
unsafe extern "C" fn frame_selector_match(mut ch: ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < strlen(defaults.frame_selectors) {
        if ch as ::core::ffi::c_int
            == *defaults.frame_selectors.offset(i as isize) as ::core::ffi::c_int
        {
            return i as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    if ch as ::core::ffi::c_int >= '0' as i32
        && ch as ::core::ffi::c_int <= '9' as i32
        && (ch as ::core::ffi::c_int - '0' as i32) as size_t >= strlen(defaults.frame_selectors)
    {
        return ch as ::core::ffi::c_int - '0' as i32;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn read_string(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut history_id: ::core::ffi::c_int,
    mut fn_0: completion_fn,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input((*spec).prompt, history_id, fn_0);
    }
    if !input.is_null() {
        *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
        (**arg).type_0 = (*spec).type_0;
        (**arg).string = input;
        return ::core::ptr::null_mut::<cmdret>();
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn read_keymap(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input(
            (*spec).prompt,
            hist_KEYMAP as ::core::ffi::c_int,
            Some(
                keymap_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !input.is_null() {
        let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
        map = find_keymap(input);
        if map.is_null() {
            let mut ret: *mut cmdret = cmdret_new(
                RET_FAILURE,
                b"unknown keymap '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                input,
            );
            free(input as *mut ::core::ffi::c_void);
            return ret;
        }
        *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
        (**arg).type_0 = (*spec).type_0;
        (**arg).arg.keymap = map;
        (**arg).string = input;
        return ::core::ptr::null_mut::<cmdret>();
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn read_keydesc(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input(
            (*spec).prompt,
            hist_KEY as ::core::ffi::c_int,
            Some(
                trivial_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !input.is_null() {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        let mut key: *mut rp_key =
            xmalloc(::core::mem::size_of::<rp_key>() as size_t) as *mut rp_key;
        ret = parse_keydesc(input, key);
        if !ret.is_null() {
            free(key as *mut ::core::ffi::c_void);
            return ret;
        }
        *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
        (**arg).type_0 = (*spec).type_0;
        (**arg).arg.key = key;
        (**arg).string = input;
        return ::core::ptr::null_mut::<cmdret>();
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn group_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut cur: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    list = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*list).next = list;
    (*list).prev = list;
    cur = ({
        let mut __mptr: *const list_head = rp_groups.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
            as *mut rp_group
    }) as *mut rp_group;
    while &raw mut (*cur).node != &raw mut rp_groups {
        let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        s = sbuf_new(0 as size_t);
        if !(*cur).name.is_null() {
            sbuf_copy(s, (*cur).name);
        } else {
            sbuf_printf(
                s,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                (*cur).number,
            );
        }
        list_add_tail(&raw mut (*s).node, list);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(56 as ::core::ffi::c_ulong as isize))
                as *mut rp_group
        }) as *mut rp_group;
    }
    return list;
}
unsafe extern "C" fn colon_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut i: ::core::ffi::c_int = 0;
    let mut uc: *mut user_command = ::core::ptr::null_mut::<user_command>();
    let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    list = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*list).next = list;
    (*list).prev = list;
    i = 0 as ::core::ffi::c_int;
    while i < alias_list_last {
        s = sbuf_new(0 as size_t);
        sbuf_copy(s, (*alias_list.offset(i as isize)).name);
        sbuf_concat(s, b" \0" as *const u8 as *const ::core::ffi::c_char);
        list_add_tail(&raw mut (*s).node, list);
        i += 1;
    }
    uc = ({
        let mut __mptr: *const list_head = user_commands.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(40 as ::core::ffi::c_ulong as isize))
            as *mut user_command
    }) as *mut user_command;
    while &raw mut (*uc).node != &raw mut user_commands {
        s = sbuf_new(0 as size_t);
        sbuf_copy(s, (*uc).name);
        sbuf_concat(s, b" \0" as *const u8 as *const ::core::ffi::c_char);
        list_add_tail(&raw mut (*s).node, list);
        uc = ({
            let mut __mptr: *const list_head = (*uc).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(40 as ::core::ffi::c_ulong as isize))
                as *mut user_command
        }) as *mut user_command;
    }
    return list;
}
unsafe extern "C" fn read_command(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    return read_string(
        spec,
        s,
        hist_COMMAND as ::core::ffi::c_int,
        Some(colon_completions as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head),
        arg,
    );
}
unsafe extern "C" fn exec_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut n: size_t = 256 as size_t;
    let mut partial: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut line: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut head: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut completion_string: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    head = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*head).next = head;
    (*head).prev = head;
    completion_string = xsprintf(
        b"bash -c \"compgen -ac %s|sort\"\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        str,
    );
    file = popen(
        completion_string,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    free(completion_string as *mut ::core::ffi::c_void);
    if file.is_null() {
        printf(
            b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
            b"actions.c\0" as *const u8 as *const ::core::ffi::c_char,
            1927 as ::core::ffi::c_int,
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
        );
        printf(b"popen failed\n\0" as *const u8 as *const ::core::ffi::c_char);
        fflush(stdout);
        return head;
    }
    partial = xmalloc(n) as *mut ::core::ffi::c_char;
    line = sbuf_new(0 as size_t);
    while !fgets(partial, n as ::core::ffi::c_int, file).is_null() {
        sbuf_concat(line, partial);
        if feof(file) != 0
            || *sbuf_get(line)
                .offset(strlen(sbuf_get(line)) as isize)
                .offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == '\n' as i32
        {
            let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut elem: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
            s = sbuf_get(line);
            if *s
                .offset(strlen(s) as isize)
                .offset(-(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int
                == '\n' as i32
            {
                *s.offset(strlen(s) as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize)) =
                    '\0' as i32 as ::core::ffi::c_char;
            }
            elem = sbuf_new(0 as size_t);
            sbuf_copy(elem, s);
            list_add_tail(&raw mut (*elem).node, head);
            sbuf_clear(line);
        }
    }
    sbuf_free(line);
    free(partial as *mut ::core::ffi::c_void);
    pclose(file);
    return head;
}
unsafe extern "C" fn read_shellcmd(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
    mut command_name: *const ::core::ffi::c_char,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    ret = read_string(
        spec,
        s,
        hist_SHELLCMD as ::core::ffi::c_int,
        Some(exec_completions as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head),
        arg,
    );
    if !command_name.is_null() && s.is_null() && ret.is_null() && !(**arg).string.is_null() {
        let mut buf: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        buf = sbuf_new(0 as size_t);
        sbuf_printf(
            buf,
            b"%s %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            command_name,
            (**arg).string,
        );
        history_add(hist_COMMAND as ::core::ffi::c_int, sbuf_get(buf));
        sbuf_free(buf);
    }
    return ret;
}
unsafe extern "C" fn read_frame(mut s: *mut sbuf, mut arg: *mut *mut cmdarg) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut fnum: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut c: KeySym = 0;
    let mut keysym_buf: [::core::ffi::c_char; 513] = [0; 513];
    let mut keysym_bufsize: ::core::ffi::c_int =
        ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as ::core::ffi::c_int;
    let mut mod_0: ::core::ffi::c_uint = 0;
    let mut wins: *mut Window = ::core::ptr::null_mut::<Window>();
    let mut i: ::core::ffi::c_int = 0;
    let mut cur_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut frames: ::core::ffi::c_int = 0;
    if s.is_null() {
        frames = 0 as ::core::ffi::c_int;
        cur_screen = ({
            let mut __mptr: *const list_head = rp_screens.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
        while &raw mut (*cur_screen).node != &raw mut rp_screens {
            frames += num_frames(cur_screen);
            cur_screen = ({
                let mut __mptr: *const list_head = (*cur_screen).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
        wins = xmalloc((::core::mem::size_of::<Window>() as size_t).wrapping_mul(frames as size_t))
            as *mut Window;
        i = 0 as ::core::ffi::c_int;
        cur_screen = ({
            let mut __mptr: *const list_head = rp_screens.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
        while &raw mut (*cur_screen).node != &raw mut rp_screens {
            let mut attr: XSetWindowAttributes = XSetWindowAttributes {
                background_pixmap: 0,
                background_pixel: 0,
                border_pixmap: 0,
                border_pixel: 0,
                bit_gravity: 0,
                win_gravity: 0,
                backing_store: 0,
                backing_planes: 0,
                backing_pixel: 0,
                save_under: 0,
                event_mask: 0,
                do_not_propagate_mask: 0,
                override_redirect: 0,
                colormap: 0,
                cursor: 0,
            };
            attr.border_pixel = rp_glob_screen.fg_color;
            attr.background_pixel = rp_glob_screen.bg_color;
            attr.override_redirect = True;
            cur_frame = ({
                let mut __mptr: *const list_head = (*cur_screen).frames.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut rp_frame
            }) as *mut rp_frame;
            while &raw mut (*cur_frame).node != &raw mut (*cur_screen).frames {
                let mut width: ::core::ffi::c_int = 0;
                let mut height: ::core::ffi::c_int = 0;
                let mut num: *mut ::core::ffi::c_char =
                    ::core::ptr::null_mut::<::core::ffi::c_char>();
                num = frame_selector((*cur_frame).number as ::core::ffi::c_uint);
                width = defaults.bar_x_padding * 2 as ::core::ffi::c_int
                    + rp_text_width(cur_screen, num, -(1 as ::core::ffi::c_int));
                height = (*(*cur_screen).xft_font).ascent
                    + (*(*cur_screen).xft_font).descent
                    + defaults.bar_y_padding * 2 as ::core::ffi::c_int;
                *wins.offset(i as isize) = XCreateWindow(
                    dpy,
                    (*cur_screen).root,
                    (*cur_screen).left + (*cur_frame).x,
                    (*cur_screen).top + (*cur_frame).y,
                    width as ::core::ffi::c_uint,
                    height as ::core::ffi::c_uint,
                    1 as ::core::ffi::c_uint,
                    CopyFromParent as ::core::ffi::c_int,
                    CopyFromParent as ::core::ffi::c_uint,
                    ::core::ptr::null_mut::<Visual>(),
                    (CWOverrideRedirect | CWBorderPixel | CWBackPixel) as ::core::ffi::c_ulong,
                    &raw mut attr,
                );
                XMapWindow(dpy, *wins.offset(i as isize));
                XClearWindow(dpy, *wins.offset(i as isize));
                rp_draw_string(
                    cur_screen,
                    *wins.offset(i as isize) as Drawable,
                    STYLE_NORMAL,
                    defaults.bar_x_padding,
                    defaults.bar_y_padding + (*(*cur_screen).xft_font).ascent,
                    num,
                    -(1 as ::core::ffi::c_int),
                );
                free(num as *mut ::core::ffi::c_void);
                i += 1;
                cur_frame = ({
                    let mut __mptr: *const list_head = (*cur_frame).node.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(32 as ::core::ffi::c_ulong as isize))
                        as *mut rp_frame
                }) as *mut rp_frame;
            }
            cur_screen = ({
                let mut __mptr: *const list_head = (*cur_screen).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
        XSync(dpy, False);
        read_single_key(
            &raw mut c,
            &raw mut mod_0,
            &raw mut keysym_buf as *mut ::core::ffi::c_char,
            keysym_bufsize,
        );
        i = 0 as ::core::ffi::c_int;
        while i < frames {
            XDestroyWindow(dpy, *wins.offset(i as isize));
            i += 1;
        }
        free(wins as *mut ::core::ffi::c_void);
        if strlen(&raw mut keysym_buf as *mut ::core::ffi::c_char) == 1 as size_t {
            fnum = frame_selector_match(keysym_buf[0 as ::core::ffi::c_int as usize]);
            if fnum == -(1 as ::core::ffi::c_int) {
                return cmdret_new(
                    RET_FAILURE,
                    b"unknown frame selector `%s'\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut keysym_buf as *mut ::core::ffi::c_char,
                );
            }
        } else {
            return cmdret_new(
                RET_FAILURE,
                b"frame selector too long `%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                &raw mut keysym_buf as *mut ::core::ffi::c_char,
            );
        }
    } else {
        fnum = string_to_positive_int(sbuf_get(s));
        if fnum == -(1 as ::core::ffi::c_int) {
            return cmdret_new(
                RET_FAILURE,
                b"invalid frame selector `%s', negative or too big\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                sbuf_get(s),
            );
        }
    }
    frame = find_frame_number(fnum);
    if !frame.is_null() {
        *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
        (**arg).type_0 = arg_FRAME as ::core::ffi::c_int;
        (**arg).string = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (**arg).arg.frame = frame;
        return ::core::ptr::null_mut::<cmdret>();
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"frame not found\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn read_window(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut n: ::core::ffi::c_int = 0;
    if !s.is_null() {
        name = xstrdup(sbuf_get(s));
    } else {
        name = get_input(
            (*spec).prompt,
            hist_WINDOW as ::core::ffi::c_int,
            Some(
                window_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !name.is_null() {
        n = string_to_positive_int(name);
        if n >= 0 as ::core::ffi::c_int {
            let mut elem: *mut rp_window_elem = group_find_window_by_number(rp_current_group, n);
            if !elem.is_null() {
                win = (*elem).win;
            }
        } else {
            win = find_window_name(name, 1 as ::core::ffi::c_int);
            if win.is_null() {
                win = find_window_name(name, 0 as ::core::ffi::c_int);
            }
        }
        if !win.is_null() {
            *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
            (**arg).type_0 = arg_WINDOW as ::core::ffi::c_int;
            (**arg).arg.win = win;
            (**arg).string = name;
            return ::core::ptr::null_mut::<cmdret>();
        } else {
            free(name as *mut ::core::ffi::c_void);
            *arg = ::core::ptr::null_mut::<cmdarg>();
            return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
        }
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn parse_wingravity(mut data: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if strcasecmp(
        data,
        b"northwest\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
        || strcasecmp(data, b"nw\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"7\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = NorthWestGravity;
    }
    if strcasecmp(data, b"north\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcasecmp(data, b"n\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"8\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = NorthGravity;
    }
    if strcasecmp(
        data,
        b"northeast\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
        || strcasecmp(data, b"ne\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"9\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = NorthEastGravity;
    }
    if strcasecmp(data, b"west\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcasecmp(data, b"w\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"4\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = WestGravity;
    }
    if strcasecmp(data, b"center\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcasecmp(data, b"c\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"5\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = CenterGravity;
    }
    if strcasecmp(data, b"east\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcasecmp(data, b"e\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"6\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = EastGravity;
    }
    if strcasecmp(
        data,
        b"southwest\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
        || strcasecmp(data, b"sw\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"1\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = SouthWestGravity;
    }
    if strcasecmp(data, b"south\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcasecmp(data, b"s\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"2\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = SouthGravity;
    }
    if strcasecmp(
        data,
        b"southeast\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
        || strcasecmp(data, b"se\0" as *const u8 as *const ::core::ffi::c_char) == 0
        || strcmp(data, b"3\0" as *const u8 as *const ::core::ffi::c_char) == 0
    {
        ret = SouthEastGravity;
    }
    return ret;
}
unsafe extern "C" fn read_gravity(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input(
            (*spec).prompt,
            hist_GRAVITY as ::core::ffi::c_int,
            Some(
                trivial_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !input.is_null() {
        let mut g: ::core::ffi::c_int = parse_wingravity(input);
        if g == -(1 as ::core::ffi::c_int) {
            let mut ret: *mut cmdret = cmdret_new(
                RET_FAILURE,
                b"bad gravity '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                input,
            );
            free(input as *mut ::core::ffi::c_void);
            return ret;
        }
        *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
        (**arg).type_0 = arg_GRAVITY as ::core::ffi::c_int;
        (**arg).arg.gravity = g;
        (**arg).string = input;
        return ::core::ptr::null_mut::<cmdret>();
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn find_group(mut str: *mut ::core::ffi::c_char) -> *mut rp_group {
    let mut group: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut n: ::core::ffi::c_int = 0;
    n = string_to_positive_int(str);
    if n >= 0 as ::core::ffi::c_int {
        group = groups_find_group_by_number(n);
        if !group.is_null() {
            return group;
        }
    }
    group = groups_find_group_by_name(str, 1 as ::core::ffi::c_int);
    if !group.is_null() {
        return group;
    }
    group = groups_find_group_by_name(str, 0 as ::core::ffi::c_int);
    return group;
}
unsafe extern "C" fn read_group(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input(
            (*spec).prompt,
            hist_GROUP as ::core::ffi::c_int,
            Some(
                group_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !input.is_null() {
        let mut g: *mut rp_group = find_group(input);
        if !g.is_null() {
            *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
            (**arg).type_0 = arg_GROUP as ::core::ffi::c_int;
            (**arg).arg.group = g;
            (**arg).string = input;
            return ::core::ptr::null_mut::<cmdret>();
        } else {
            let mut ret: *mut cmdret = cmdret_new(
                RET_FAILURE,
                b"unknown group '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                input,
            );
            free(input as *mut ::core::ffi::c_void);
            return ret;
        }
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn hook_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut entry: *mut rp_hook_db_entry = ::core::ptr::null_mut::<rp_hook_db_entry>();
    list = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*list).next = list;
    (*list).prev = list;
    entry = &raw mut rp_hook_db as *mut rp_hook_db_entry;
    while !(*entry).name.is_null() {
        let mut hookname: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        hookname = sbuf_new(0 as size_t);
        sbuf_copy(hookname, (*entry).name);
        list_add_tail(&raw mut (*hookname).node, list);
        entry = entry.offset(1);
    }
    return list;
}
unsafe extern "C" fn read_hook(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input(
            (*spec).prompt,
            hist_HOOK as ::core::ffi::c_int,
            Some(
                hook_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !input.is_null() {
        let mut hook: *mut list_head = hook_lookup(input);
        if !hook.is_null() {
            *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
            (**arg).type_0 = arg_HOOK as ::core::ffi::c_int;
            (**arg).arg.hook = hook;
            (**arg).string = input;
            return ::core::ptr::null_mut::<cmdret>();
        } else {
            let mut ret: *mut cmdret = cmdret_new(
                RET_FAILURE,
                b"unknown hook '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                input,
            );
            free(input as *mut ::core::ffi::c_void);
            return ret;
        }
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn find_variable(mut str: *mut ::core::ffi::c_char) -> *mut set_var {
    let mut cur: *mut set_var = ::core::ptr::null_mut::<set_var>();
    cur = ({
        let mut __mptr: *const list_head = set_vars.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut set_var
    }) as *mut set_var;
    while &raw mut (*cur).node != &raw mut set_vars {
        if strcmp(str, (*cur).var) == 0 {
            return cur;
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut set_var
        }) as *mut set_var;
    }
    return ::core::ptr::null_mut::<set_var>();
}
unsafe extern "C" fn var_completions(mut str: *mut ::core::ffi::c_char) -> *mut list_head {
    let mut list: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut cur: *mut set_var = ::core::ptr::null_mut::<set_var>();
    list = xmalloc(::core::mem::size_of::<list_head>() as size_t) as *mut list_head;
    (*list).next = list;
    (*list).prev = list;
    cur = ({
        let mut __mptr: *const list_head = set_vars.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut set_var
    }) as *mut set_var;
    while &raw mut (*cur).node != &raw mut set_vars {
        let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        s = sbuf_new(0 as size_t);
        sbuf_copy(s, (*cur).var);
        list_add_tail(&raw mut (*s).node, list);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut set_var
        }) as *mut set_var;
    }
    return list;
}
unsafe extern "C" fn read_variable(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input(
            (*spec).prompt,
            hist_VARIABLE as ::core::ffi::c_int,
            Some(
                var_completions as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !input.is_null() {
        let mut var: *mut set_var = find_variable(input);
        if var.is_null() {
            let mut ret: *mut cmdret = cmdret_new(
                RET_FAILURE,
                b"unknown variable '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                input,
            );
            free(input as *mut ::core::ffi::c_void);
            return ret;
        }
        *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
        (**arg).type_0 = arg_VARIABLE as ::core::ffi::c_int;
        (**arg).arg.variable = var as *mut set_var;
        (**arg).string = input;
        return ::core::ptr::null_mut::<cmdret>();
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn read_number(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !s.is_null() {
        input = xstrdup(sbuf_get(s));
    } else {
        input = get_input(
            (*spec).prompt,
            hist_OTHER as ::core::ffi::c_int,
            Some(
                trivial_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if !input.is_null() {
        let mut ep: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut lval: ::core::ffi::c_long = 0;
        *__errno_location() = 0 as ::core::ffi::c_int;
        lval = strtol(input, &raw mut ep, 10 as ::core::ffi::c_int);
        if *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\0' as i32
            || *ep as ::core::ffi::c_int != '\0' as i32
        {
            return cmdret_new(
                RET_FAILURE,
                b"malformed number `%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                input,
            );
        }
        if *__errno_location() == ERANGE && (lval == LONG_MAX || lval == LONG_MIN)
            || (lval > INT_MAX as ::core::ffi::c_long || lval < INT_MIN as ::core::ffi::c_long)
        {
            return cmdret_new(
                RET_FAILURE,
                b"out of range number `%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                input,
            );
        }
        *arg = xmalloc(::core::mem::size_of::<cmdarg>() as size_t) as *mut cmdarg;
        (**arg).type_0 = arg_NUMBER as ::core::ffi::c_int;
        (**arg).arg.number = lval as ::core::ffi::c_int;
        (**arg).string = input;
        return ::core::ptr::null_mut::<cmdret>();
    }
    *arg = ::core::ptr::null_mut::<cmdarg>();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn read_arg(
    mut spec: *mut argspec,
    mut s: *mut sbuf,
    mut arg: *mut *mut cmdarg,
    mut command_name: *const ::core::ffi::c_char,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    match (*spec).type_0 {
        2 | 0 | 13 => {
            ret = read_string(
                spec,
                s,
                hist_OTHER as ::core::ffi::c_int,
                Some(
                    trivial_completions
                        as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
                ),
                arg,
            );
        }
        7 => {
            ret = read_keymap(spec, s, arg);
        }
        8 => {
            ret = read_keydesc(spec, s, arg);
        }
        1 => {
            ret = read_number(spec, s, arg);
        }
        9 => {
            ret = read_gravity(spec, s, arg);
        }
        5 => {
            ret = read_command(spec, s, arg);
        }
        6 => {
            ret = read_shellcmd(spec, s, arg, command_name);
        }
        4 => {
            ret = read_window(spec, s, arg);
        }
        3 => {
            ret = read_frame(s, arg);
        }
        10 => {
            ret = read_group(spec, s, arg);
        }
        11 => {
            ret = read_hook(spec, s, arg);
        }
        12 => {
            ret = read_variable(spec, s, arg);
        }
        _ => {}
    }
    return ret;
}
unsafe extern "C" fn parsed_input_to_args(
    mut num_args: ::core::ffi::c_int,
    mut argspec: *mut argspec,
    mut list: *mut list_head,
    mut args: *mut list_head,
    mut parsed_args: *mut ::core::ffi::c_int,
    mut command_name: *const ::core::ffi::c_char,
) -> *mut cmdret {
    let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut arg: *mut cmdarg = ::core::ptr::null_mut::<cmdarg>();
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    *parsed_args = 0 as ::core::ffi::c_int;
    s = ({
        let mut __mptr: *const list_head = (*list).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    while &raw mut (*s).node != list {
        if *parsed_args >= num_args {
            break;
        }
        ret = read_arg(
            argspec.offset(*parsed_args as isize) as *mut argspec,
            s,
            &raw mut arg,
            command_name,
        );
        if !ret.is_null() {
            return ret;
        }
        list_add_tail(&raw mut (*arg).node, args);
        *parsed_args += 1;
        s = ({
            let mut __mptr: *const list_head = (*s).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
    }
    return ::core::ptr::null_mut::<cmdret>();
}
unsafe extern "C" fn fill_in_missing_args(
    mut cmd: *mut user_command,
    mut list: *mut list_head,
    mut args: *mut list_head,
    mut command_name: *const ::core::ffi::c_char,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut arg: *mut cmdarg = ::core::ptr::null_mut::<cmdarg>();
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    ret = parsed_input_to_args(
        (*cmd).num_args,
        (*cmd).args,
        list,
        args,
        &raw mut i,
        command_name,
    );
    if !ret.is_null() {
        return ret;
    }
    while i < (*cmd).i_required_args {
        ret = read_arg(
            (*cmd).args.offset(i as isize) as *mut argspec,
            ::core::ptr::null_mut::<sbuf>(),
            &raw mut arg,
            command_name,
        );
        if !ret.is_null() {
            return ret;
        }
        list_add_tail(&raw mut (*arg).node, args);
        i += 1;
    }
    return ::core::ptr::null_mut::<cmdret>();
}
unsafe extern "C" fn parse_args(
    mut str: *mut ::core::ffi::c_char,
    mut list: *mut list_head,
    mut nargs: ::core::ffi::c_int,
    mut raw: ::core::ffi::c_int,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut i: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut str_escape: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut in_str: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut gobble: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut parsed_args: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if str.is_null() {
        return ::core::ptr::null_mut::<cmdret>();
    }
    tmp = xmalloc(strlen(str).wrapping_add(1 as size_t)) as *mut ::core::ffi::c_char;
    i = str;
    while *i != 0 {
        if raw != 0 && parsed_args >= nargs {
            let mut s: *mut sbuf = sbuf_new(0 as size_t);
            if raw == 0 {
                while *i as ::core::ffi::c_int != 0
                    && *(*__ctype_b_loc())
                        .offset(*i as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                {
                    i = i.offset(1);
                }
            }
            if *i != 0 {
                sbuf_concat(s, i);
                list_add_tail(&raw mut (*s).node, list);
            }
            len = 0 as ::core::ffi::c_int;
            break;
        } else {
            if gobble != 0 {
                while *i as ::core::ffi::c_int != 0
                    && *(*__ctype_b_loc())
                        .offset(*i as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                {
                    i = i.offset(1);
                }
                gobble = 0 as ::core::ffi::c_int;
            }
            if str_escape != 0 {
                *tmp.offset(len as isize) = *i;
                len += 1;
                str_escape = 0 as ::core::ffi::c_int;
            } else if *i as ::core::ffi::c_int == '\\' as i32 {
                str_escape = 1 as ::core::ffi::c_int;
            } else if *i as ::core::ffi::c_int == '"' as i32 {
                if in_str != 0 {
                    let mut s_0: *mut sbuf = sbuf_new(0 as size_t);
                    sbuf_nconcat(s_0, tmp, len);
                    list_add_tail(&raw mut (*s_0).node, list);
                    len = 0 as ::core::ffi::c_int;
                    gobble = 1 as ::core::ffi::c_int;
                    in_str = 0 as ::core::ffi::c_int;
                    parsed_args += 1;
                } else if len == 0 as ::core::ffi::c_int {
                    in_str = 1 as ::core::ffi::c_int;
                } else {
                    ret = cmdret_new(
                        RET_FAILURE,
                        b"parse error in '%s'\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        str,
                    );
                    break;
                }
            } else if *(*__ctype_b_loc())
                .offset(*i as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
                && in_str == 0
            {
                let mut s_1: *mut sbuf = sbuf_new(0 as size_t);
                sbuf_nconcat(s_1, tmp, len);
                list_add_tail(&raw mut (*s_1).node, list);
                len = 0 as ::core::ffi::c_int;
                gobble = 1 as ::core::ffi::c_int;
                parsed_args += 1;
            } else {
                *tmp.offset(len as isize) = *i;
                len += 1;
            }
            i = i.offset(1);
        }
    }
    if ret.is_null() && len != 0 {
        let mut s_2: *mut sbuf = sbuf_new(0 as size_t);
        sbuf_nconcat(s_2, tmp, len);
        list_add_tail(&raw mut (*s_2).node, list);
    }
    free(tmp as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn arg_array(mut head: *mut list_head) -> *mut *mut cmdarg {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut args: *mut *mut cmdarg = ::core::ptr::null_mut::<*mut cmdarg>();
    let mut cur: *mut cmdarg = ::core::ptr::null_mut::<cmdarg>();
    args = xmalloc(
        (::core::mem::size_of::<*mut cmdarg>() as size_t)
            .wrapping_mul((list_size(head) + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut cmdarg;
    cur = ({
        let mut __mptr: *const list_head = (*head).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut cmdarg
    }) as *mut cmdarg;
    while &raw mut (*cur).node != head {
        let ref mut fresh5 = *args.offset(i as isize);
        *fresh5 = cur;
        i += 1;
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut cmdarg
        }) as *mut cmdarg;
    }
    let ref mut fresh6 = *args.offset(list_size(head) as isize);
    *fresh6 = ::core::ptr::null_mut::<cmdarg>();
    return args;
}
unsafe extern "C" fn arg_free(mut arg: *mut cmdarg) {
    if !arg.is_null() {
        free((*arg).string as *mut ::core::ffi::c_void);
        match (*arg).type_0 {
            8 => {
                free((*arg).arg.key as *mut ::core::ffi::c_void);
            }
            0 | 2 | 1 | 4 | 3 | 5 | 6 | 7 | 9 | 10 | 11 | 12 | 13 => {}
            _ => {
                printf(
                    b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                    b"actions.c\0" as *const u8 as *const ::core::ffi::c_char,
                    2693 as ::core::ffi::c_int,
                    b"error\0" as *const u8 as *const ::core::ffi::c_char,
                );
                printf(b"Missed an arg type.\n\0" as *const u8 as *const ::core::ffi::c_char);
                fflush(stdout);
            }
        }
        free(arg as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn command(
    mut interactive: ::core::ffi::c_int,
    mut data: *mut ::core::ffi::c_char,
) -> *mut cmdret {
    let mut current_block: u64;
    static mut alias_recursive_depth: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut result: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut rest: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut uc: *mut user_command = ::core::ptr::null_mut::<user_command>();
    let mut i: ::core::ffi::c_int = 0;
    if data.is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    input = xstrdup(data);
    cmd = input;
    while *cmd as ::core::ffi::c_int != 0
        && *(*__ctype_b_loc()).offset(*cmd as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        cmd = cmd.offset(1);
    }
    rest = cmd;
    while *rest as ::core::ffi::c_int != 0
        && *(*__ctype_b_loc()).offset(*rest as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
    {
        rest = rest.offset(1);
    }
    if *rest != 0 {
        *rest = 0 as ::core::ffi::c_char;
        rest = rest.offset(1);
    }
    i = 0 as ::core::ffi::c_int;
    loop {
        if !(i < alias_list_last) {
            current_block = 7172762164747879670;
            break;
        }
        if strcmp(cmd, (*alias_list.offset(i as isize)).name) == 0 {
            let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
            s = sbuf_new(0 as size_t);
            sbuf_concat(s, (*alias_list.offset(i as isize)).alias);
            if !rest.is_null() && *rest as ::core::ffi::c_int != 0 {
                sbuf_printf_concat(
                    s,
                    b" %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    rest,
                );
            }
            alias_recursive_depth += 1;
            if alias_recursive_depth >= MAX_ALIAS_RECURSIVE_DEPTH {
                result = cmdret_new(
                    RET_FAILURE,
                    b"command: alias recursion has exceeded maximum depth\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            } else {
                result = command(interactive, sbuf_get(s));
            }
            alias_recursive_depth -= 1;
            sbuf_free(s);
            current_block = 1653590504658306688;
            break;
        } else {
            i += 1;
        }
    }
    match current_block {
        7172762164747879670 => {
            uc = ({
                let mut __mptr: *const list_head = user_commands.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(40 as ::core::ffi::c_ulong as isize))
                    as *mut user_command
            }) as *mut user_command;
            loop {
                if !(&raw mut (*uc).node != &raw mut user_commands) {
                    current_block = 1623252117315916725;
                    break;
                }
                if strcmp(cmd, (*uc).name) == 0 {
                    let mut scur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
                    let mut acur: *mut cmdarg = ::core::ptr::null_mut::<cmdarg>();
                    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
                    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
                    let mut head: list_head = list_head {
                        next: ::core::ptr::null::<list_head>() as *mut list_head,
                        prev: ::core::ptr::null::<list_head>() as *mut list_head,
                    };
                    let mut args: list_head = list_head {
                        next: ::core::ptr::null::<list_head>() as *mut list_head,
                        prev: ::core::ptr::null::<list_head>() as *mut list_head,
                    };
                    let mut nargs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut raw: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    args.next = &raw mut args;
                    args.prev = &raw mut args;
                    head.next = &raw mut head;
                    head.prev = &raw mut head;
                    i = 0 as ::core::ffi::c_int;
                    while i < (*uc).num_args {
                        if (*(*uc).args.offset(i as isize)).type_0 == arg_REST as ::core::ffi::c_int
                            || (*(*uc).args.offset(i as isize)).type_0
                                == arg_COMMAND as ::core::ffi::c_int
                            || (*(*uc).args.offset(i as isize)).type_0
                                == arg_SHELLCMD as ::core::ffi::c_int
                            || (*(*uc).args.offset(i as isize)).type_0
                                == arg_RAW as ::core::ffi::c_int
                        {
                            raw = 1 as ::core::ffi::c_int;
                            nargs = i;
                            break;
                        } else {
                            i += 1;
                        }
                    }
                    result = parse_args(rest, &raw mut head, nargs, raw);
                    if result.is_null() {
                        if interactive != 0 {
                            result =
                                fill_in_missing_args(uc, &raw mut head, &raw mut args, (*uc).name);
                        } else {
                            let mut parsed_args: ::core::ffi::c_int = 0;
                            result = parsed_input_to_args(
                                (*uc).num_args,
                                (*uc).args,
                                &raw mut head,
                                &raw mut args,
                                &raw mut parsed_args,
                                (*uc).name,
                            );
                        }
                        if result.is_null() {
                            if interactive != 0 && list_size(&raw mut args) < (*uc).i_required_args
                                || interactive == 0
                                    && list_size(&raw mut args) < (*uc).ni_required_args
                            {
                                result = cmdret_new(
                                    RET_FAILURE,
                                    b"not enough arguments.\0" as *const u8
                                        as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                );
                            } else if list_size(&raw mut head) > (*uc).num_args {
                                result = cmdret_new(
                                    RET_FAILURE,
                                    b"too many arguments.\0" as *const u8
                                        as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                );
                            } else {
                                let mut cmdargs: *mut *mut cmdarg = arg_array(&raw mut args);
                                result = (*uc).func.expect("non-null function pointer")(
                                    interactive,
                                    cmdargs,
                                );
                                free(cmdargs as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                    iter = head.next;
                    scur = ({
                        let mut __mptr: *const list_head = iter;
                        (__mptr as *mut ::core::ffi::c_char)
                            .offset(-(24 as ::core::ffi::c_ulong as isize))
                            as *mut sbuf
                    }) as *mut sbuf;
                    tmp = (*iter).next;
                    while iter != &raw mut head {
                        sbuf_free(scur);
                        iter = tmp;
                        scur = ({
                            let mut __mptr: *const list_head = iter;
                            (__mptr as *mut ::core::ffi::c_char)
                                .offset(-(24 as ::core::ffi::c_ulong as isize))
                                as *mut sbuf
                        }) as *mut sbuf;
                        tmp = (*iter).next;
                    }
                    iter = args.next;
                    acur = ({
                        let mut __mptr: *const list_head = iter;
                        (__mptr as *mut ::core::ffi::c_char)
                            .offset(-(24 as ::core::ffi::c_ulong as isize))
                            as *mut cmdarg
                    }) as *mut cmdarg;
                    tmp = (*iter).next;
                    while iter != &raw mut args {
                        arg_free(acur);
                        iter = tmp;
                        acur = ({
                            let mut __mptr: *const list_head = iter;
                            (__mptr as *mut ::core::ffi::c_char)
                                .offset(-(24 as ::core::ffi::c_ulong as isize))
                                as *mut cmdarg
                        }) as *mut cmdarg;
                        tmp = (*iter).next;
                    }
                    current_block = 1653590504658306688;
                    break;
                } else {
                    uc = ({
                        let mut __mptr: *const list_head = (*uc).node.next;
                        (__mptr as *mut ::core::ffi::c_char)
                            .offset(-(40 as ::core::ffi::c_ulong as isize))
                            as *mut user_command
                    }) as *mut user_command;
                }
            }
            match current_block {
                1653590504658306688 => {}
                _ => {
                    printf(
                        b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
                        b"actions.c\0" as *const u8 as *const ::core::ffi::c_char,
                        2833 as ::core::ffi::c_int,
                        b"warning\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"command \"%s\" unknown, ignored\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        cmd,
                    );
                    fflush(stdout);
                    result = cmdret_new(
                        RET_FAILURE,
                        MESSAGE_UNKNOWN_COMMAND.as_ptr() as *mut ::core::ffi::c_char,
                        cmd,
                    );
                }
            }
        }
        _ => {}
    }
    free(input as *mut ::core::ffi::c_void);
    return result;
}
unsafe extern "C" fn cmd_colon(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut result: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        input = get_input(
            MESSAGE_PROMPT_COMMAND.as_ptr() as *mut ::core::ffi::c_char,
            hist_COMMAND as ::core::ffi::c_int,
            Some(
                colon_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    } else {
        input = get_more_input(
            MESSAGE_PROMPT_COMMAND.as_ptr() as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            hist_COMMAND as ::core::ffi::c_int,
            BASIC,
            Some(
                colon_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    }
    if input.is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    result = command(1 as ::core::ffi::c_int, input);
    free(input as *mut ::core::ffi::c_void);
    return result;
}
unsafe extern "C" fn cmd_exec(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    spawn(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        0 as ::core::ffi::c_int,
        current_frame(),
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_execa(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    spawn(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<rp_frame>(),
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_execf(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    spawn(
        (**args.offset(1 as ::core::ffi::c_int as isize)).string,
        0 as ::core::ffi::c_int,
        (**args.offset(0 as ::core::ffi::c_int as isize)).arg.frame,
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn spawn(
    mut cmd: *mut ::core::ffi::c_char,
    mut raw: ::core::ffi::c_int,
    mut frame: *mut rp_frame,
) -> ::core::ffi::c_int {
    let mut child: *mut rp_child_info = ::core::ptr::null_mut::<rp_child_info>();
    let mut pid: ::core::ffi::c_int = 0;
    pid = fork() as ::core::ffi::c_int;
    if pid == 0 as ::core::ffi::c_int {
        putenv((*rp_current_screen).display_string);
        if setsid() == -(1 as ::core::ffi::c_int) {
            let mut ctty: ::core::ffi::c_int = 0;
            ctty = open(
                b"/dev/tty\0" as *const u8 as *const ::core::ffi::c_char,
                O_RDONLY,
            );
            if ctty != -(1 as ::core::ffi::c_int) {
                ioctl(ctty, TIOCNOTTY as ::core::ffi::c_ulong);
                close(ctty);
            }
            setpgid(0 as __pid_t, 0 as __pid_t);
        }
        if raw != 0 {
            execl(cmd, cmd, NULL as *mut ::core::ffi::c_char);
        }
        execl(
            b"/bin/sh\0" as *const u8 as *const ::core::ffi::c_char,
            b"sh\0" as *const u8 as *const ::core::ffi::c_char,
            b"-c\0" as *const u8 as *const ::core::ffi::c_char,
            cmd,
            NULL as *mut ::core::ffi::c_char,
        );
        _exit(EXIT_FAILURE);
    }
    child = xmalloc(::core::mem::size_of::<rp_child_info>() as size_t) as *mut rp_child_info;
    (*child).cmd = xstrdup(cmd);
    (*child).pid = pid;
    (*child).terminated = 0 as ::core::ffi::c_int;
    (*child).frame = frame;
    (*child).group = rp_current_group;
    (*child).screen = rp_current_screen;
    (*child).window_mapped = 0 as ::core::ffi::c_int;
    list_add(&raw mut (*child).node, &raw mut rp_children);
    return pid;
}
unsafe extern "C" fn cmd_newwm(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    rp_exec_newwm = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_quit(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    kill_signalled = 1 as ::core::ffi::c_int;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_time(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut timep: time_t = 0;
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    timep = time(::core::ptr::null_mut::<time_t>());
    tmp = ctime(&raw mut timep);
    msg = xstrdup(tmp);
    *msg.offset(strcspn(msg, b"\n\0" as *const u8 as *const ::core::ffi::c_char) as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    ret = cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        msg,
    );
    free(msg as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn cmd_number(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut old_number: ::core::ffi::c_int = 0;
    let mut new_number: ::core::ffi::c_int = 0;
    let mut other_win: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    let mut win: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
    new_number = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    if !(*args.offset(1 as ::core::ffi::c_int as isize)).is_null() {
        win = group_find_window_by_number(
            rp_current_group,
            (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number,
        );
    } else {
        win = group_find_window(
            &raw mut (*rp_current_group).mapped_windows,
            current_window(),
        );
    }
    if new_number >= 0 as ::core::ffi::c_int && !win.is_null() {
        other_win = group_find_window_by_number(rp_current_group, new_number);
        if !other_win.is_null() {
            old_number = (*win).number;
            (*other_win).number = old_number;
            group_resort_window(rp_current_group, other_win);
        } else {
            numset_release((*rp_current_group).numset, (*win).number);
        }
        (*win).number = new_number;
        numset_add_num((*rp_current_group).numset, new_number);
        group_resort_window(rp_current_group, win);
        update_window_names((*(*win).win).scr, defaults.window_fmt);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_windows(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut window_list: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut dummy: ::core::ffi::c_int = 0;
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut fmt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        fmt = defaults.window_fmt;
    } else {
        fmt = (**args.offset(0 as ::core::ffi::c_int as isize)).string;
    }
    if interactive != 0 {
        s = rp_current_screen;
        if hide_bar(s) == 0 || defaults.bar_timeout > 0 as ::core::ffi::c_int {
            show_bar(s, fmt);
        }
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    } else {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        window_list = sbuf_new(0 as size_t);
        get_window_list(
            fmt,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            window_list,
            &raw mut dummy,
            &raw mut dummy,
        );
        ret = cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sbuf_get(window_list),
        );
        sbuf_free(window_list);
        return ret;
    };
}
unsafe extern "C" fn cmd_abort(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_redisplay(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    force_maximize(current_window());
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_escape(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut key: *mut rp_key = ::core::ptr::null_mut::<rp_key>();
    let mut action: *mut rp_action = ::core::ptr::null_mut::<rp_action>();
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut top: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    top = find_keymap(defaults.top_kmap);
    map = find_keymap(ROOT_KEYMAP.as_ptr() as *mut ::core::ffi::c_char);
    key = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.key;
    action = find_keybinding(prefix_key.sym, prefix_key.state, map);
    if !action.is_null()
        && strcmp(
            (*action).data,
            b"other\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
    {
        (*action).key = (*key).sym;
        (*action).state = (*key).state;
    }
    action = find_keybinding(prefix_key.sym, 0 as ::core::ffi::c_uint, map);
    if !action.is_null()
        && strcmp(
            (*action).data,
            b"meta\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
    {
        (*action).key = (*key).sym;
        if (*key).state != 0 as ::core::ffi::c_uint {
            (*action).state = 0 as ::core::ffi::c_uint;
        } else {
            (*action).state = RP_CONTROL_MASK as ::core::ffi::c_uint;
        }
    }
    ungrab_keys_all_wins();
    action = find_keybinding(prefix_key.sym, prefix_key.state, top);
    if !action.is_null()
        && strcmp(
            (*action).data,
            b"readkey root\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
    {
        (*action).key = (*key).sym;
        (*action).state = (*key).state;
    }
    grab_keys_all_wins();
    prefix_key.sym = (*key).sym;
    prefix_key.state = (*key).state;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_echo(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    marked_message_printf(
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn read_split(
    mut str: *mut ::core::ffi::c_char,
    mut max: ::core::ffi::c_int,
    mut p: *mut ::core::ffi::c_int,
) -> *mut cmdret {
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    if sscanf(
        str,
        b"%d/%d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut a,
        &raw mut b,
    ) == 2 as ::core::ffi::c_int
    {
        *p = (max as ::core::ffi::c_float * a as ::core::ffi::c_float / b as ::core::ffi::c_float)
            as ::core::ffi::c_int;
    } else if sscanf(str, b"%d\0" as *const u8 as *const ::core::ffi::c_char, p)
        == 1 as ::core::ffi::c_int
    {
        if *p < 0 as ::core::ffi::c_int {
            *p = max + *p;
        }
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"bad split '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            str,
        );
    }
    return ::core::ptr::null_mut::<cmdret>();
}
unsafe extern "C" fn cmd_v_split(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut pixels: ::core::ffi::c_int = 0;
    push_frame_undo(rp_current_screen);
    frame = current_frame();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        pixels = (*frame).height / 2 as ::core::ffi::c_int;
    } else {
        ret = read_split(
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            (*frame).height,
            &raw mut pixels,
        );
        if !ret.is_null() {
            return ret;
        }
    }
    if pixels > 0 as ::core::ffi::c_int {
        h_split_frame(frame, pixels);
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"vsplit: %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_h_split(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut pixels: ::core::ffi::c_int = 0;
    push_frame_undo(rp_current_screen);
    frame = current_frame();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        pixels = (*frame).width / 2 as ::core::ffi::c_int;
    } else {
        ret = read_split(
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            (*frame).width,
            &raw mut pixels,
        );
        if !ret.is_null() {
            return ret;
        }
    }
    if pixels > 0 as ::core::ffi::c_int {
        v_split_frame(frame, pixels);
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"hsplit: %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_only(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    push_frame_undo(rp_current_screen);
    remove_all_splits();
    maximize(current_window());
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_remove(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = rp_current_screen;
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    push_frame_undo(rp_current_screen);
    if num_frames(s) <= 1 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"remove: cannot remove only frame\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    frame = find_frame_next(current_frame());
    if !frame.is_null() {
        remove_frame(current_frame());
        set_active_frame(frame, 0 as ::core::ffi::c_int);
        show_frame_indicator(0 as ::core::ffi::c_int);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_shrink(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    push_frame_undo(rp_current_screen);
    resize_shrink_to_window(current_frame());
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
static mut resize_bindings: [resize_binding; 17] = [
    resize_binding {
        key: rp_key {
            sym: INPUT_ABORT_KEY as KeySym,
            state: INPUT_ABORT_MODIFIER as ::core::ffi::c_uint,
        },
        action: RESIZE_ABORT,
    },
    resize_binding {
        key: rp_key {
            sym: RESIZE_VGROW_KEY as KeySym,
            state: RESIZE_VGROW_MODIFIER as ::core::ffi::c_uint,
        },
        action: RESIZE_VGROW,
    },
    resize_binding {
        key: rp_key {
            sym: RESIZE_VSHRINK_KEY as KeySym,
            state: RESIZE_VSHRINK_MODIFIER as ::core::ffi::c_uint,
        },
        action: RESIZE_VSHRINK,
    },
    resize_binding {
        key: rp_key {
            sym: RESIZE_HGROW_KEY as KeySym,
            state: RESIZE_HGROW_MODIFIER as ::core::ffi::c_uint,
        },
        action: RESIZE_HGROW,
    },
    resize_binding {
        key: rp_key {
            sym: RESIZE_HSHRINK_KEY as KeySym,
            state: RESIZE_HSHRINK_MODIFIER as ::core::ffi::c_uint,
        },
        action: RESIZE_HSHRINK,
    },
    resize_binding {
        key: rp_key {
            sym: RESIZE_SHRINK_TO_WINDOW_KEY as KeySym,
            state: RESIZE_SHRINK_TO_WINDOW_MODIFIER as ::core::ffi::c_uint,
        },
        action: RESIZE_TO_WINDOW,
    },
    resize_binding {
        key: rp_key {
            sym: RESIZE_END_KEY as KeySym,
            state: RESIZE_END_MODIFIER as ::core::ffi::c_uint,
        },
        action: RESIZE_END,
    },
    resize_binding {
        key: rp_key {
            sym: XK_Escape as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_ABORT,
    },
    resize_binding {
        key: rp_key {
            sym: XK_Down as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_VGROW,
    },
    resize_binding {
        key: rp_key {
            sym: XK_Up as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_VSHRINK,
    },
    resize_binding {
        key: rp_key {
            sym: XK_Right as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_HGROW,
    },
    resize_binding {
        key: rp_key {
            sym: XK_Left as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_HSHRINK,
    },
    resize_binding {
        key: rp_key {
            sym: XK_j as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_VGROW,
    },
    resize_binding {
        key: rp_key {
            sym: XK_k as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_VSHRINK,
    },
    resize_binding {
        key: rp_key {
            sym: XK_l as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_HGROW,
    },
    resize_binding {
        key: rp_key {
            sym: XK_h as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_HSHRINK,
    },
    resize_binding {
        key: rp_key {
            sym: 0 as KeySym,
            state: 0 as ::core::ffi::c_uint,
        },
        action: RESIZE_UNKNOWN,
    },
];
unsafe extern "C" fn cmd_resize(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = rp_current_screen;
    if interactive != 0 && (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        let mut buffer: [::core::ffi::c_char; 513] = [0; 513];
        let mut mod_0: ::core::ffi::c_uint = 0;
        let mut c: KeySym = 0;
        let mut bk: *mut list_head = ::core::ptr::null_mut::<list_head>();
        if num_frames(s) < 2 as ::core::ffi::c_int {
            return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
        }
        bk = screen_copy_frameset(s);
        grab_rat();
        XGrabKeyboard(
            dpy,
            (*s).key_window,
            False,
            GrabModeAsync,
            GrabModeAsync,
            CurrentTime as Time,
        );
        loop {
            let mut binding: *mut resize_binding = ::core::ptr::null_mut::<resize_binding>();
            show_frame_message(
                b"Resize frame\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
            read_key(
                &raw mut c,
                &raw mut mod_0,
                &raw mut buffer as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 513]>() as ::core::ffi::c_int,
            );
            mod_0 = x11_mask_to_rp_mask(mod_0);
            binding = &raw mut resize_bindings as *mut resize_binding as *mut resize_binding;
            while (*binding).action as u64 != 0 {
                if c == (*binding).key.sym && mod_0 == (*binding).key.state {
                    break;
                }
                binding = binding.offset(1);
            }
            if (*binding).action as ::core::ffi::c_uint
                == RESIZE_VGROW as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                resize_frame_vertically(current_frame(), defaults.frame_resize_unit);
            } else if (*binding).action as ::core::ffi::c_uint
                == RESIZE_VSHRINK as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                resize_frame_vertically(current_frame(), -defaults.frame_resize_unit);
            } else if (*binding).action as ::core::ffi::c_uint
                == RESIZE_HGROW as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                resize_frame_horizontally(current_frame(), defaults.frame_resize_unit);
            } else if (*binding).action as ::core::ffi::c_uint
                == RESIZE_HSHRINK as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                resize_frame_horizontally(current_frame(), -defaults.frame_resize_unit);
            } else if (*binding).action as ::core::ffi::c_uint
                == RESIZE_TO_WINDOW as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                resize_shrink_to_window(current_frame());
            } else if (*binding).action as ::core::ffi::c_uint
                == RESIZE_ABORT as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
                screen_restore_frameset(s, bk);
                cur = ({
                    let mut __mptr: *const list_head = (*s).frames.next;
                    (__mptr as *mut ::core::ffi::c_char)
                        .offset(-(32 as ::core::ffi::c_ulong as isize))
                        as *mut rp_frame
                }) as *mut rp_frame;
                while &raw mut (*cur).node != &raw mut (*s).frames {
                    maximize_all_windows_in_frame(cur);
                    cur = ({
                        let mut __mptr: *const list_head = (*cur).node.next;
                        (__mptr as *mut ::core::ffi::c_char)
                            .offset(-(32 as ::core::ffi::c_ulong as isize))
                            as *mut rp_frame
                    }) as *mut rp_frame;
                }
                break;
            } else {
                if !((*binding).action as ::core::ffi::c_uint
                    == RESIZE_END as ::core::ffi::c_int as ::core::ffi::c_uint)
                {
                    continue;
                }
                frameset_free(bk);
                break;
            }
        }
        free(bk as *mut ::core::ffi::c_void);
        hide_frame_indicator();
        ungrab_rat();
        XUngrabKeyboard(dpy, CurrentTime as Time);
    } else if !(*args.offset(0 as ::core::ffi::c_int as isize)).is_null()
        && !(*args.offset(1 as ::core::ffi::c_int as isize)).is_null()
    {
        resize_frame_horizontally(
            current_frame(),
            (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number,
        );
        resize_frame_vertically(
            current_frame(),
            (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number,
        );
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"resize: two numeric arguments required\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_resizeunit(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.frame_resize_unit,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number >= 0 as ::core::ffi::c_int {
        defaults.frame_resize_unit = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"set resizeunit: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_banish(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    s = rp_current_screen;
    XWarpPointer(
        dpy,
        None_0 as Window,
        (*s).root,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        (*s).left + (*s).width - 2 as ::core::ffi::c_int,
        (*s).top + (*s).height - 2 as ::core::ffi::c_int,
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_banishrel(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = rp_current_screen;
    let mut w: *mut rp_window = current_window();
    let mut f: *mut rp_frame = current_frame();
    if !w.is_null() {
        XWarpPointer(
            dpy,
            None_0 as Window,
            (*w).w,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_uint,
            0 as ::core::ffi::c_uint,
            (*w).x + (*w).width - 2 as ::core::ffi::c_int,
            (*w).y + (*w).height - 2 as ::core::ffi::c_int,
        );
    } else {
        XWarpPointer(
            dpy,
            None_0 as Window,
            (*s).root,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_uint,
            0 as ::core::ffi::c_uint,
            (*f).x + (*f).width,
            (*f).y + (*f).height,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_ratinfo(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut root_win: Window = 0;
    let mut child_win: Window = 0;
    let mut mouse_x: ::core::ffi::c_int = 0;
    let mut mouse_y: ::core::ffi::c_int = 0;
    let mut root_x: ::core::ffi::c_int = 0;
    let mut root_y: ::core::ffi::c_int = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    s = rp_current_screen;
    XQueryPointer(
        dpy,
        (*s).root,
        &raw mut root_win,
        &raw mut child_win,
        &raw mut mouse_x,
        &raw mut mouse_y,
        &raw mut root_x,
        &raw mut root_y,
        &raw mut mask,
    );
    return cmdret_new(
        RET_SUCCESS,
        b"%d %d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mouse_x,
        mouse_y,
    );
}
unsafe extern "C" fn cmd_ratrelinfo(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut rpw: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut f: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut root_win: Window = 0;
    let mut child_win: Window = 0;
    let mut mouse_x: ::core::ffi::c_int = 0;
    let mut mouse_y: ::core::ffi::c_int = 0;
    let mut root_x: ::core::ffi::c_int = 0;
    let mut root_y: ::core::ffi::c_int = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    s = rp_current_screen;
    rpw = current_window();
    f = current_frame();
    if !rpw.is_null() {
        XQueryPointer(
            dpy,
            (*rpw).w,
            &raw mut root_win,
            &raw mut child_win,
            &raw mut mouse_x,
            &raw mut mouse_y,
            &raw mut root_x,
            &raw mut root_y,
            &raw mut mask,
        );
    } else {
        XQueryPointer(
            dpy,
            (*s).root,
            &raw mut root_win,
            &raw mut child_win,
            &raw mut mouse_x,
            &raw mut mouse_y,
            &raw mut root_x,
            &raw mut root_y,
            &raw mut mask,
        );
        root_x -= (*f).x;
        root_y -= (*f).y;
    }
    return cmdret_new(
        RET_SUCCESS,
        b"%d %d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        root_x,
        root_y,
    );
}
unsafe extern "C" fn cmd_ratwarp(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    s = rp_current_screen;
    XWarpPointer(
        dpy,
        None_0 as Window,
        (*s).root,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number,
        (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number,
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_ratrelwarp(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    XWarpPointer(
        dpy,
        None_0 as Window,
        None_0 as Window,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number,
        (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number,
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_ratclick(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut button: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if !(*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        button = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
        if button < 1 as ::core::ffi::c_int || button > 3 as ::core::ffi::c_int {
            return cmdret_new(
                RET_SUCCESS,
                b"ratclick: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    }
    return cmdret_new(
        RET_FAILURE,
        b"ratclick: Please compile with the Xtst extension\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn cmd_rathold(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut button: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if !(*args.offset(1 as ::core::ffi::c_int as isize)).is_null() {
        button = (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number;
        if button < 1 as ::core::ffi::c_int || button > 3 as ::core::ffi::c_int {
            return cmdret_new(
                RET_SUCCESS,
                b"ratclick: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    }
    return cmdret_new(
        RET_FAILURE,
        b"rathold: Please compile with the Xtst extension\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn cmd_curframe(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if interactive != 0 {
        show_frame_indicator(1 as ::core::ffi::c_int);
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    } else {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*current_frame()).number,
        );
    };
}
unsafe extern "C" fn cmd_license(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = rp_current_screen;
    let mut x: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
    let mut y: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut max_width: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut license_text: [*mut ::core::ffi::c_char; 25] = [
        b"ratpoison 1.4.9\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"Copyright (C) 2000, 2001, 2002, 2003, 2004 Shawn Betts\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ratpoison is free software; you can redistribute it and/or modify \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"it under the terms of the GNU General Public License as published by \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"the Free Software Foundation; either version 2, or (at your option) \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"any later version.\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ratpoison is distributed in the hope that it will be useful, \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"but WITHOUT ANY WARRANTY; without even the implied warranty of \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"GNU General Public License for more details.\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"You should have received a copy of the GNU General Public License \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"along with this software; see the file COPYING.  If not, write to \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"the Free Software Foundation, Inc., 59 Temple Place, Suite 330, \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"Boston, MA 02111-1307 USA\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"Send bugreports, fixes, enhancements, t-shirts, money, beer & pizza \0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"to ratpoison-devel@nongnu.org or visit \0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"http://www.nongnu.org/ratpoison/\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"[Press any key to end.] \0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
    ];
    if !current_window().is_null() {
        XUninstallColormap(dpy, (*current_window()).colormap);
    }
    XInstallColormap(dpy, (*s).def_cmap);
    XMapRaised(dpy, (*s).help_window);
    i = 0 as ::core::ffi::c_int;
    while !license_text[i as usize].is_null() {
        let mut tmp: ::core::ffi::c_int = 0;
        tmp = rp_text_width(s, license_text[i as usize], -(1 as ::core::ffi::c_int));
        if tmp > max_width {
            max_width = tmp;
        }
        i += 1;
    }
    x = (*s).left + ((*s).width - max_width) / 2 as ::core::ffi::c_int;
    y = (*s).top
        + ((*s).height - i * ((*(*s).xft_font).ascent + (*(*s).xft_font).descent))
            / 2 as ::core::ffi::c_int;
    if x < 0 as ::core::ffi::c_int {
        x = 0 as ::core::ffi::c_int;
    }
    if y < 0 as ::core::ffi::c_int {
        y = 0 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while !license_text[i as usize].is_null() {
        rp_draw_string(
            s,
            (*s).help_window as Drawable,
            STYLE_NORMAL,
            x,
            y + (*(*s).xft_font).ascent,
            license_text[i as usize],
            -(1 as ::core::ffi::c_int),
        );
        y += (*(*s).xft_font).ascent + (*(*s).xft_font).descent;
        i += 1;
    }
    read_any_key();
    XUnmapWindow(dpy, (*s).help_window);
    if !current_window().is_null() {
        XUninstallColormap(dpy, (*s).def_cmap);
        XInstallColormap(dpy, (*current_window()).colormap);
    }
    if (*rp_current_screen).bar_is_raised != 0 {
        redraw_last_message();
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_help(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    if !(*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        map = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.keymap;
    } else {
        map = find_keymap(ROOT_KEYMAP.as_ptr() as *mut ::core::ffi::c_char);
    }
    if interactive != 0 {
        let mut s: *mut rp_screen = rp_current_screen;
        let mut i: ::core::ffi::c_int = 0;
        let mut old_i: ::core::ffi::c_int = 0;
        let mut x: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
        let mut y: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut header_offset: ::core::ffi::c_int = 0;
        let mut width: ::core::ffi::c_int = 0;
        let mut max_width: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut drawing_keys: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut keysym_name: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        if !current_window().is_null() {
            XUninstallColormap(dpy, (*current_window()).colormap);
        }
        XInstallColormap(dpy, (*s).def_cmap);
        XMapRaised(dpy, (*s).help_window);
        rp_draw_string(
            s,
            (*s).help_window as Drawable,
            STYLE_NORMAL,
            10 as ::core::ffi::c_int,
            y + (*(*s).xft_font).ascent,
            b"ratpoison key bindings\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            -(1 as ::core::ffi::c_int),
        );
        y += ((*(*s).xft_font).ascent + (*(*s).xft_font).descent) * 2 as ::core::ffi::c_int;
        if map == find_keymap(ROOT_KEYMAP.as_ptr() as *mut ::core::ffi::c_char) {
            rp_draw_string(
                s,
                (*s).help_window as Drawable,
                STYLE_NORMAL,
                10 as ::core::ffi::c_int,
                y + (*(*s).xft_font).ascent,
                b"Command key: \0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                -(1 as ::core::ffi::c_int),
            );
            keysym_name = keysym_to_string(prefix_key.sym, prefix_key.state);
            rp_draw_string(
                s,
                (*s).help_window as Drawable,
                STYLE_NORMAL,
                10 as ::core::ffi::c_int
                    + rp_text_width(
                        s,
                        b"Command key: \0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        -(1 as ::core::ffi::c_int),
                    ),
                y + (*(*s).xft_font).ascent,
                keysym_name,
                -(1 as ::core::ffi::c_int),
            );
            free(keysym_name as *mut ::core::ffi::c_void);
            y += ((*(*s).xft_font).ascent + (*(*s).xft_font).descent) * 2 as ::core::ffi::c_int;
        }
        header_offset = y;
        old_i = 0 as ::core::ffi::c_int;
        i = old_i;
        while i < (*map).actions_last && old_i < (*map).actions_last {
            if drawing_keys != 0 {
                keysym_name = keysym_to_string(
                    (*(*map).actions.offset(i as isize)).key,
                    (*(*map).actions.offset(i as isize)).state,
                );
                rp_draw_string(
                    s,
                    (*s).help_window as Drawable,
                    STYLE_NORMAL,
                    x,
                    y + (*(*s).xft_font).ascent,
                    keysym_name,
                    -(1 as ::core::ffi::c_int),
                );
                width = rp_text_width(s, keysym_name, -(1 as ::core::ffi::c_int));
                if width > max_width {
                    max_width = width;
                }
                free(keysym_name as *mut ::core::ffi::c_void);
            } else {
                rp_draw_string(
                    s,
                    (*s).help_window as Drawable,
                    STYLE_NORMAL,
                    x,
                    y + (*(*s).xft_font).ascent,
                    (*(*map).actions.offset(i as isize)).data,
                    -(1 as ::core::ffi::c_int),
                );
                width = rp_text_width(
                    s,
                    (*(*map).actions.offset(i as isize)).data,
                    -(1 as ::core::ffi::c_int),
                );
                if width > max_width {
                    max_width = width;
                }
            }
            y += (*(*s).xft_font).ascent + (*(*s).xft_font).descent;
            if y + ((*(*s).xft_font).ascent + (*(*s).xft_font).descent) >= (*s).top + (*s).height {
                if drawing_keys != 0 {
                    x += max_width + 10 as ::core::ffi::c_int;
                    drawing_keys = 0 as ::core::ffi::c_int;
                    i = old_i;
                } else {
                    x += max_width + 20 as ::core::ffi::c_int;
                    drawing_keys = 1 as ::core::ffi::c_int;
                    i += 1;
                    old_i = i;
                }
                max_width = 0 as ::core::ffi::c_int;
                y = header_offset;
            } else {
                i += 1;
                if i == (*map).actions_last && drawing_keys != 0 {
                    x += max_width + 10 as ::core::ffi::c_int;
                    drawing_keys = 0 as ::core::ffi::c_int;
                    y = header_offset;
                    i = old_i;
                    max_width = 0 as ::core::ffi::c_int;
                }
            }
        }
        read_any_key();
        XUnmapWindow(dpy, (*s).help_window);
        if !current_window().is_null() {
            XUninstallColormap(dpy, (*s).def_cmap);
            XInstallColormap(dpy, (*current_window()).colormap);
        }
        if (*rp_current_screen).bar_is_raised != 0 {
            redraw_last_message();
        }
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    } else {
        let mut help_list: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        let mut keysym_name_0: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut i_0: ::core::ffi::c_int = 0;
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        help_list = sbuf_new(0 as size_t);
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < (*map).actions_last {
            keysym_name_0 = keysym_to_string(
                (*(*map).actions.offset(i_0 as isize)).key,
                (*(*map).actions.offset(i_0 as isize)).state,
            );
            sbuf_concat(help_list, keysym_name_0);
            free(keysym_name_0 as *mut ::core::ffi::c_void);
            sbuf_concat(help_list, b" \0" as *const u8 as *const ::core::ffi::c_char);
            sbuf_concat(help_list, (*(*map).actions.offset(i_0 as isize)).data);
            if i_0 < (*map).actions_last - 1 as ::core::ffi::c_int {
                sbuf_concat(
                    help_list,
                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            i_0 += 1;
        }
        ret = cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sbuf_get(help_list),
        );
        sbuf_free(help_list);
        return ret;
    };
}
unsafe extern "C" fn set_rudeness(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut num: ::core::ffi::c_int = 0;
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            rp_honour_transient_raise
                | rp_honour_normal_raise << 1 as ::core::ffi::c_int
                | rp_honour_transient_map << 2 as ::core::ffi::c_int
                | rp_honour_normal_map << 3 as ::core::ffi::c_int,
        );
    }
    num = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    if num < 0 as ::core::ffi::c_int || num > 15 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"rudeness: invalid level '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        );
    }
    rp_honour_transient_raise = if num & 1 as ::core::ffi::c_int != 0 {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    rp_honour_normal_raise = if num & 2 as ::core::ffi::c_int != 0 {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    rp_honour_transient_map = if num & 4 as ::core::ffi::c_int != 0 {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    rp_honour_normal_map = if num & 8 as ::core::ffi::c_int != 0 {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_rudeness(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    printf(
        b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
        b"actions.c\0" as *const u8 as *const ::core::ffi::c_char,
        3823 as ::core::ffi::c_int,
        b"warning\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(
        b"command \"rudeness\" is deprecated, use \"set rudeness\" instead\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(stdout);
    return set_rudeness(args);
}
#[no_mangle]
pub unsafe extern "C" fn wingravity_to_string(
    mut g: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    match g {
        NorthWestGravity => {
            return b"nw\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        WestGravity => {
            return b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        SouthWestGravity => {
            return b"sw\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        NorthGravity => {
            return b"n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        CenterGravity => {
            return b"c\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        SouthGravity => {
            return b"s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        NorthEastGravity => {
            return b"ne\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        EastGravity => {
            return b"e\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        SouthEastGravity => {
            return b"se\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        _ => {}
    }
    return b"Unknown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
}
unsafe extern "C" fn cmd_gravity(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut gravity: ::core::ffi::c_int = 0;
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    win = current_window();
    if win.is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            wingravity_to_string((*win).gravity),
        );
    }
    gravity = parse_wingravity((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    if gravity < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"gravity: unknown gravity\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else {
        (*win).gravity = gravity;
        maximize(win);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_wingravity(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            wingravity_to_string(defaults.win_gravity),
        );
    }
    defaults.win_gravity = (**args.offset(0 as ::core::ffi::c_int as isize))
        .arg
        .gravity;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_transgravity(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            wingravity_to_string(defaults.trans_gravity),
        );
    }
    defaults.trans_gravity = (**args.offset(0 as ::core::ffi::c_int as isize))
        .arg
        .gravity;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_maxsizegravity(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            wingravity_to_string(defaults.maxsize_gravity),
        );
    }
    defaults.maxsize_gravity = (**args.offset(0 as ::core::ffi::c_int as isize))
        .arg
        .gravity;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_msgwait(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.bar_timeout,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"msgwait: %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    } else {
        defaults.bar_timeout = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_msgwait(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    printf(
        b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
        b"actions.c\0" as *const u8 as *const ::core::ffi::c_char,
        3933 as ::core::ffi::c_int,
        b"warning\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(
        b"command \"msgwait\" is deprecated, use \"set msgwait\" instead\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(stdout);
    return set_msgwait(args);
}
unsafe extern "C" fn set_framemsgwait(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.frame_indicator_timeout,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number < -(1 as ::core::ffi::c_int) {
        return cmdret_new(
            RET_FAILURE,
            b"framemsgwait: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    } else {
        defaults.frame_indicator_timeout =
            (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_bargravity(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            wingravity_to_string(defaults.bar_location),
        );
    }
    defaults.bar_location = (**args.offset(0 as ::core::ffi::c_int as isize))
        .arg
        .gravity;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn update_gc(mut s: *mut rp_screen) {
    let mut gcv: XGCValues = XGCValues {
        function: 0,
        plane_mask: 0,
        foreground: 0,
        background: 0,
        line_width: 0,
        line_style: 0,
        cap_style: 0,
        join_style: 0,
        fill_style: 0,
        fill_rule: 0,
        arc_mode: 0,
        tile: 0,
        stipple: 0,
        ts_x_origin: 0,
        ts_y_origin: 0,
        font: 0,
        subwindow_mode: 0,
        graphics_exposures: 0,
        clip_x_origin: 0,
        clip_y_origin: 0,
        clip_mask: 0,
        dash_offset: 0,
        dashes: 0,
    };
    gcv.foreground = rp_glob_screen.fg_color;
    gcv.background = rp_glob_screen.bg_color;
    gcv.function = GXcopy;
    gcv.line_width = 1 as ::core::ffi::c_int;
    gcv.subwindow_mode = IncludeInferiors;
    XFreeGC(dpy, (*s).normal_gc);
    (*s).normal_gc = XCreateGC(
        dpy,
        (*s).root as Drawable,
        (GCForeground | GCBackground | GCFunction | GCLineWidth | GCSubwindowMode)
            as ::core::ffi::c_ulong,
        &raw mut gcv,
    );
    gcv.foreground = rp_glob_screen.bg_color;
    gcv.background = rp_glob_screen.fg_color;
    XFreeGC(dpy, (*s).inverse_gc);
    (*s).inverse_gc = XCreateGC(
        dpy,
        (*s).root as Drawable,
        (GCForeground | GCBackground | GCFunction | GCLineWidth | GCSubwindowMode)
            as ::core::ffi::c_ulong,
        &raw mut gcv,
    );
}
unsafe extern "C" fn set_historysize(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.history_size,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"set historysize: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    defaults.history_size = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_historycompaction(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.history_compaction,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 0 as ::core::ffi::c_int
        && (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 1 as ::core::ffi::c_int
    {
        return cmdret_new(
            RET_FAILURE,
            b"set historycompaction: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    defaults.history_compaction = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_historyexpansion(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.history_expansion,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 0 {
        return cmdret_new(
            RET_FAILURE,
            b"Not compiled with libhistory\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 0 as ::core::ffi::c_int
        && (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 1 as ::core::ffi::c_int
    {
        return cmdret_new(
            RET_SUCCESS,
            b"set historyexpansion: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    defaults.history_expansion = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_font(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut font: *mut XftFont = ::core::ptr::null_mut::<XftFont>();
    let mut s: *mut rp_screen = rp_current_screen;
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.font_string,
        );
    }
    font = XftFontOpenName(
        dpy,
        (*s).screen_num,
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
    );
    if font.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"set font: unknown font\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    XftFontClose(dpy, (*s).xft_font);
    (*s).xft_font = font;
    free(defaults.font_string as *mut ::core::ffi::c_void);
    defaults.font_string = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_padding(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut l: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.padding_left,
            defaults.padding_top,
            defaults.padding_right,
            defaults.padding_bottom,
        );
    }
    l = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    t = (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number;
    r = (**args.offset(2 as ::core::ffi::c_int as isize)).arg.number;
    b = (**args.offset(3 as ::core::ffi::c_int as isize)).arg.number;
    if l < 0 as ::core::ffi::c_int
        || t < 0 as ::core::ffi::c_int
        || r < 0 as ::core::ffi::c_int
        || b < 0 as ::core::ffi::c_int
    {
        return cmdret_new(
            RET_FAILURE,
            b"set padding: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    frame = ({
        let mut __mptr: *const list_head = (*rp_current_screen).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*frame).node != &raw mut (*rp_current_screen).frames {
        let mut bk_pos: ::core::ffi::c_int = 0;
        let mut bk_len: ::core::ffi::c_int = 0;
        bk_pos = (*frame).x;
        bk_len = (*frame).width;
        if (*frame).x == defaults.padding_left {
            (*frame).x = l;
            (*frame).width += bk_pos - l;
        }
        if bk_pos + bk_len
            == (*rp_current_screen).left + (*rp_current_screen).width - defaults.padding_right
        {
            (*frame).width =
                (*rp_current_screen).left + (*rp_current_screen).width - r - (*frame).x;
        }
        bk_pos = (*frame).y;
        bk_len = (*frame).height;
        if (*frame).y == defaults.padding_top {
            (*frame).y = t;
            (*frame).height += bk_pos - t;
        }
        if bk_pos + bk_len
            == (*rp_current_screen).top + (*rp_current_screen).height - defaults.padding_bottom
        {
            (*frame).height =
                (*rp_current_screen).top + (*rp_current_screen).height - b - (*frame).y;
        }
        maximize_all_windows_in_frame(frame);
        frame = ({
            let mut __mptr: *const list_head = (*frame).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    defaults.padding_left = l;
    defaults.padding_right = r;
    defaults.padding_top = t;
    defaults.padding_bottom = b;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_border(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.window_border_width,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"set border: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    defaults.window_border_width = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    win = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*win).node != &raw mut rp_mapped_window {
        if !win_get_frame(win).is_null() {
            maximize(win);
        }
        win = ({
            let mut __mptr: *const list_head = (*win).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_barborder(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.bar_border_width,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"set barborder: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    defaults.bar_border_width = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        XSetWindowBorderWidth(
            dpy,
            (*cur).bar_window,
            defaults.bar_border_width as ::core::ffi::c_uint,
        );
        XSetWindowBorderWidth(
            dpy,
            (*cur).frame_window,
            defaults.bar_border_width as ::core::ffi::c_uint,
        );
        XSetWindowBorderWidth(
            dpy,
            (*cur).input_window,
            defaults.bar_border_width as ::core::ffi::c_uint,
        );
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_barinpadding(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut new_value: ::core::ffi::c_int = 0;
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.bar_in_padding,
        );
    }
    new_value = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    if new_value != 0 as ::core::ffi::c_int && new_value != 1 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"set barinpadding: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    defaults.bar_in_padding = new_value;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_inputwidth(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.input_window_size,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"set inputwidth: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    defaults.input_window_size = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_waitcursor(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.wait_for_key_cursor,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 0 as ::core::ffi::c_int
        && (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 1 as ::core::ffi::c_int
    {
        return cmdret_new(
            RET_FAILURE,
            b"set waitcursor: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    defaults.wait_for_key_cursor = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_infofmt(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.info_fmt,
        );
    }
    free(defaults.info_fmt as *mut ::core::ffi::c_void);
    defaults.info_fmt = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_topkmap(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.top_kmap,
        );
    }
    if find_keymap((**args.offset(0 as ::core::ffi::c_int as isize)).string).is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"Unknown keymap %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        );
    }
    ungrab_keys_all_wins();
    free(defaults.top_kmap as *mut ::core::ffi::c_void);
    defaults.top_kmap = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    grab_keys_all_wins();
    XSync(dpy, False);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_winfmt(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.window_fmt,
        );
    }
    free(defaults.window_fmt as *mut ::core::ffi::c_void);
    defaults.window_fmt = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_winname(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        match defaults.win_name {
            WIN_NAME_TITLE => {
                return cmdret_new(
                    RET_SUCCESS,
                    b"title\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            }
            WIN_NAME_RES_NAME => {
                return cmdret_new(
                    RET_SUCCESS,
                    b"name\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            }
            WIN_NAME_RES_CLASS => {
                return cmdret_new(
                    RET_SUCCESS,
                    b"class\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            }
            _ => {
                return cmdret_new(
                    RET_FAILURE,
                    b"unknown\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            }
        }
    }
    name = (**args.offset(0 as ::core::ffi::c_int as isize)).string;
    if strncmp(
        name,
        b"title\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    ) == 0
    {
        defaults.win_name = WIN_NAME_TITLE;
    } else if strncmp(
        name,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t,
    ) == 0
    {
        defaults.win_name = WIN_NAME_RES_NAME;
    } else if strncmp(
        name,
        b"class\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t,
    ) == 0
    {
        defaults.win_name = WIN_NAME_RES_CLASS;
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"set winname: invalid argument `%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_framefmt(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.frame_fmt,
        );
    }
    free(defaults.frame_fmt as *mut ::core::ffi::c_void);
    defaults.frame_fmt = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_fgcolor(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut color: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut junk: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.fgcolor_string,
        );
    }
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if XAllocNamedColor(
            dpy,
            (*cur).def_cmap,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            &raw mut color,
            &raw mut junk,
        ) == 0
        {
            return cmdret_new(
                RET_FAILURE,
                b"set fgcolor: unknown color\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        rp_glob_screen.fg_color = color.pixel;
        update_gc(cur);
        XSetWindowBorder(dpy, (*cur).bar_window, color.pixel);
        XSetWindowBorder(dpy, (*cur).input_window, color.pixel);
        XSetWindowBorder(dpy, (*cur).frame_window, color.pixel);
        XSetWindowBorder(dpy, (*cur).help_window, color.pixel);
        if XftColorAllocName(
            dpy,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*cur).screen_num as isize))
            .root_visual,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*cur).screen_num as isize))
            .cmap,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            &raw mut (*cur).xft_fg_color,
        ) == 0
        {
            return cmdret_new(
                RET_FAILURE,
                b"set fgcolor: unknown color\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        free(defaults.fgcolor_string as *mut ::core::ffi::c_void);
        defaults.fgcolor_string = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_bgcolor(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut color: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut junk: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.bgcolor_string,
        );
    }
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if XAllocNamedColor(
            dpy,
            (*cur).def_cmap,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            &raw mut color,
            &raw mut junk,
        ) == 0
        {
            return cmdret_new(
                RET_FAILURE,
                b"set bgcolor: unknown color\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        rp_glob_screen.bg_color = color.pixel;
        update_gc(cur);
        XSetWindowBackground(dpy, (*cur).bar_window, color.pixel);
        XSetWindowBackground(dpy, (*cur).input_window, color.pixel);
        XSetWindowBackground(dpy, (*cur).frame_window, color.pixel);
        XSetWindowBackground(dpy, (*cur).help_window, color.pixel);
        if XftColorAllocName(
            dpy,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*cur).screen_num as isize))
            .root_visual,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*cur).screen_num as isize))
            .cmap,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            &raw mut (*cur).xft_bg_color,
        ) == 0
        {
            return cmdret_new(
                RET_FAILURE,
                b"set fgcolor: unknown color\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        free(defaults.bgcolor_string as *mut ::core::ffi::c_void);
        defaults.bgcolor_string = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_fwcolor(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut color: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut junk: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut win: *mut rp_window = current_window();
    let mut cur: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.fwcolor_string,
        );
    }
    cur = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur).node != &raw mut rp_screens {
        if XAllocNamedColor(
            dpy,
            (*cur).def_cmap,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            &raw mut color,
            &raw mut junk,
        ) == 0
        {
            return cmdret_new(
                RET_FAILURE,
                b"set fwcolor: unknown color\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        rp_glob_screen.fw_color = color.pixel;
        update_gc(cur);
        free(defaults.fwcolor_string as *mut ::core::ffi::c_void);
        defaults.fwcolor_string = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    if !win.is_null() {
        XSetWindowBorder(dpy, (*win).w, rp_glob_screen.fw_color);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_bwcolor(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut color: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut junk: XColor = XColor {
        pixel: 0,
        red: 0,
        green: 0,
        blue: 0,
        flags: 0,
        pad: 0,
    };
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut cur_win: *mut rp_window = current_window();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.bwcolor_string,
        );
    }
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        if XAllocNamedColor(
            dpy,
            (*cur_screen).def_cmap,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
            &raw mut color,
            &raw mut junk,
        ) == 0
        {
            return cmdret_new(
                RET_FAILURE,
                b"set bwcolor: unknown color\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        rp_glob_screen.bw_color = color.pixel;
        update_gc(cur_screen);
        free(defaults.bwcolor_string as *mut ::core::ffi::c_void);
        defaults.bwcolor_string = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    win = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*win).node != &raw mut rp_mapped_window {
        if win != cur_win {
            XSetWindowBorder(dpy, (*win).w, rp_glob_screen.bw_color);
        }
        win = ({
            let mut __mptr: *const list_head = (*win).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_setenv(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut var: *const ::core::ffi::c_char =
        (**args.offset(0 as ::core::ffi::c_int as isize)).string;
    let mut val: *const ::core::ffi::c_char =
        (**args.offset(1 as ::core::ffi::c_int as isize)).string;
    let mut ret: ::core::ffi::c_int = 0;
    ret = setenv(var, val, 1 as ::core::ffi::c_int);
    if ret == -(1 as ::core::ffi::c_int) {
        return cmdret_new(
            RET_FAILURE,
            b"cmd_setenv failed: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
    } else {
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    };
}
unsafe extern "C" fn cmd_getenv(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    value = getenv((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    if !value.is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            value,
        );
    } else {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    };
}
unsafe extern "C" fn cmd_chdir(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut dir: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        dir = get_homedir();
        if dir.is_null() {
            return cmdret_new(
                RET_FAILURE,
                b"chdir: unable to find your HOME directory\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
    } else {
        dir = (**args.offset(0 as ::core::ffi::c_int as isize)).string;
    }
    if chdir(dir) == -(1 as ::core::ffi::c_int) {
        return cmdret_new(
            RET_FAILURE,
            b"chdir: %s: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            dir,
            strerror(*__errno_location()),
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_unsetenv(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut var: *const ::core::ffi::c_char =
        (**args.offset(0 as ::core::ffi::c_int as isize)).string;
    let mut ret: ::core::ffi::c_int = 0;
    ret = unsetenv(var);
    if ret == -(1 as ::core::ffi::c_int) {
        return cmdret_new(
            RET_FAILURE,
            b"cmd_unsetenv failed: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            strerror(*__errno_location()),
        );
    } else {
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    };
}
unsafe extern "C" fn cmd_info(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut buf: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    if !current_window().is_null() {
        let mut win: *mut rp_window = current_window();
        let mut win_elem: *mut rp_window_elem = ::core::ptr::null_mut::<rp_window_elem>();
        win_elem = group_find_window(&raw mut (*rp_current_group).mapped_windows, win);
        if win_elem.is_null() {
            win_elem = group_find_window(&raw mut (*rp_current_group).unmapped_windows, win);
        }
        if win_elem.is_null() {
            let mut g: *mut rp_group = groups_find_group_by_window(win);
            if !g.is_null() {
                win_elem = group_find_window(&raw mut (*g).mapped_windows, win);
            }
            if win_elem.is_null() && !g.is_null() {
                win_elem = group_find_window(&raw mut (*g).unmapped_windows, win);
            }
        }
        if !win_elem.is_null() {
            let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
            if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
                s = defaults.info_fmt;
            } else {
                s = (**args.offset(0 as ::core::ffi::c_int as isize)).string;
            }
            buf = sbuf_new(0 as size_t);
            format_string(s, win_elem, buf);
            ret = cmdret_new(
                RET_SUCCESS,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                sbuf_get(buf),
            );
            sbuf_free(buf);
            return ret;
        }
    }
    return cmdret_new(
        RET_SUCCESS,
        b"No window.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
}
unsafe extern "C" fn cmd_lastmsg(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    show_last_message();
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_focusup(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_up(current_frame());
    if !frame.is_null() {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    } else {
        show_frame_indicator(0 as ::core::ffi::c_int);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_focusdown(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_down(current_frame());
    if !frame.is_null() {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    } else {
        show_frame_indicator(0 as ::core::ffi::c_int);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_focusleft(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_left(current_frame());
    if !frame.is_null() {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    } else {
        show_frame_indicator(0 as ::core::ffi::c_int);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_focusright(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_right(current_frame());
    if !frame.is_null() {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    } else {
        show_frame_indicator(0 as ::core::ffi::c_int);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_exchangeup(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_up(current_frame());
    if !frame.is_null() {
        exchange_with_frame(current_frame(), frame);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_exchangedown(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_down(current_frame());
    if !frame.is_null() {
        exchange_with_frame(current_frame(), frame);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_exchangeleft(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_left(current_frame());
    if !frame.is_null() {
        exchange_with_frame(current_frame(), frame);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_exchangeright(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    frame = find_frame_right(current_frame());
    if !frame.is_null() {
        exchange_with_frame(current_frame(), frame);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_swap(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut dest_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut src_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    dest_frame = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.frame;
    src_frame = if !(*args.offset(1 as ::core::ffi::c_int as isize)).is_null() {
        (**args.offset(1 as ::core::ffi::c_int as isize)).arg.frame
    } else {
        current_frame()
    };
    if rp_have_xrandr == 0 {
        s = frames_screen(src_frame);
        if screen_find_frame_by_frame(s, dest_frame).is_null() {
            return cmdret_new(
                RET_FAILURE,
                b"swap: frames on different screens\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    }
    exchange_with_frame(src_frame, dest_frame);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_restart(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    hup_signalled = 1 as ::core::ffi::c_int;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_startupmessage(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.startup_message,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 0 as ::core::ffi::c_int
        && (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 1 as ::core::ffi::c_int
    {
        return cmdret_new(
            RET_FAILURE,
            b"set startupmessage: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    defaults.startup_message = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_startup_message(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    printf(
        b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
        b"actions.c\0" as *const u8 as *const ::core::ffi::c_char,
        4751 as ::core::ffi::c_int,
        b"warning\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(
        b"command \"startup_message\" is deprecated, use \"set startupmessage\" instead\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fflush(stdout);
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            if defaults.startup_message != 0 {
                b"on\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    if strcasecmp(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        b"on\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        defaults.startup_message = 1 as ::core::ffi::c_int;
    } else if strcasecmp(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        b"off\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        defaults.startup_message = 0 as ::core::ffi::c_int;
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"startup_message: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_focuslast(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut frame: *mut rp_frame = find_last_frame();
    if !frame.is_null() {
        set_active_frame(frame, 0 as ::core::ffi::c_int);
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"focuslast: no other frame\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_link(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cmd: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    if !(*args.offset(1 as ::core::ffi::c_int as isize)).is_null() {
        map = (**args.offset(1 as ::core::ffi::c_int as isize)).arg.keymap;
    } else {
        map = find_keymap(ROOT_KEYMAP.as_ptr() as *mut ::core::ffi::c_char);
    }
    cmd = resolve_command_from_keydesc(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        0 as ::core::ffi::c_int,
        map,
    );
    if !cmd.is_null() {
        return command(interactive, cmd);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_barpadding(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d %d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.bar_x_padding,
            defaults.bar_y_padding,
        );
    }
    x = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    y = (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number;
    if x < 0 as ::core::ffi::c_int || y < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"set barpadding: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    defaults.bar_x_padding = x;
    defaults.bar_y_padding = y;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_alias(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    add_alias(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        (**args.offset(1 as ::core::ffi::c_int as isize)).string,
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_unalias(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut i: ::core::ffi::c_int = 0;
    i = find_alias_index((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    if i >= 0 as ::core::ffi::c_int {
        let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        alias_list_last -= 1;
        tmp = (*alias_list.offset(i as isize)).alias;
        let ref mut fresh2 = (*alias_list.offset(i as isize)).alias;
        *fresh2 = xstrdup((*alias_list.offset(alias_list_last as isize)).alias);
        free(tmp as *mut ::core::ffi::c_void);
        free((*alias_list.offset(alias_list_last as isize)).alias as *mut ::core::ffi::c_void);
        tmp = (*alias_list.offset(i as isize)).name;
        let ref mut fresh3 = (*alias_list.offset(i as isize)).name;
        *fresh3 = xstrdup((*alias_list.offset(alias_list_last as isize)).name);
        free(tmp as *mut ::core::ffi::c_void);
        free((*alias_list.offset(alias_list_last as isize)).name as *mut ::core::ffi::c_void);
    } else {
        return cmdret_new(
            RET_SUCCESS,
            b"unalias: alias not found\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_nextscreen(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut new_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut new_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    new_screen = screen_next();
    if screen_count() <= 1 as ::core::ffi::c_int || new_screen == rp_current_screen {
        return cmdret_new(
            RET_FAILURE,
            b"nextscreen: no other screen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    new_frame = screen_get_frame(new_screen, (*new_screen).current_frame);
    set_active_frame(new_frame, 1 as ::core::ffi::c_int);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_prevscreen(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut new_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut new_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    new_screen = screen_prev();
    if screen_count() <= 1 as ::core::ffi::c_int || new_screen == rp_current_screen {
        return cmdret_new(
            RET_SUCCESS,
            b"prevscreen: no other screen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    new_frame = screen_get_frame(new_screen, (*new_screen).current_frame);
    set_active_frame(new_frame, 1 as ::core::ffi::c_int);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_sselect(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut new_screen: ::core::ffi::c_int = 0;
    let mut new_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    new_screen = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    if new_screen < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"sselect: out of range\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    screen = screen_number(new_screen);
    if screen.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"sselect: screen %d not found\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            new_screen,
        );
    }
    new_frame = screen_get_frame(screen, (*screen).current_frame);
    set_active_frame(new_frame, 1 as ::core::ffi::c_int);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_warp(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.warp,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 0 as ::core::ffi::c_int
        && (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number != 1 as ::core::ffi::c_int
    {
        return cmdret_new(
            RET_FAILURE,
            b"set warp: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    defaults.warp = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_warp(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    printf(
        b"ratpoison:%s:%d: %s: \0" as *const u8 as *const ::core::ffi::c_char,
        b"actions.c\0" as *const u8 as *const ::core::ffi::c_char,
        4936 as ::core::ffi::c_int,
        b"warning\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(
        b"command \"warp\" is deprecated, use \"set warp\" instead\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(stdout);
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            if defaults.warp != 0 {
                b"on\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    if strcasecmp(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        b"on\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        defaults.warp = 1 as ::core::ffi::c_int;
    } else if strcasecmp(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        b"off\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        defaults.warp = 0 as ::core::ffi::c_int;
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"warp: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn sync_wins(mut s: *mut rp_screen) {
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut wintmp: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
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
    let mut i: ::core::ffi::c_uint = 0;
    let mut nwins: ::core::ffi::c_uint = 0;
    let mut dw1: Window = 0;
    let mut dw2: Window = 0;
    let mut wins: *mut Window = ::core::ptr::null_mut::<Window>();
    XQueryTree(
        dpy,
        (*s).root,
        &raw mut dw1,
        &raw mut dw2,
        &raw mut wins,
        &raw mut nwins,
    );
    win = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    wintmp = ({
        let mut __mptr: *const list_head = (*win).node.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*win).node != &raw mut rp_mapped_window {
        let mut found: ::core::ffi::c_int = 0;
        found = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_uint;
        while i < nwins {
            if (*win).w == *wins.offset(i as isize) {
                found = 1 as ::core::ffi::c_int;
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
        if found == 0 {
            ignore_badwindow += 1;
            if (*win).state == IconicState {
                withdraw_window(win);
            } else if (*win).state == NormalState {
                let mut frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
                frame = find_windows_frame(win);
                if !frame.is_null() {
                    cleanup_frame(frame);
                    if (*frame).number == (*(*win).scr).current_frame {
                        set_active_frame(frame, 0 as ::core::ffi::c_int);
                    }
                }
                withdraw_window(win);
            }
            unmanage(win);
            ignore_badwindow -= 1;
        }
        win = wintmp;
        wintmp = ({
            let mut __mptr: *const list_head = (*win).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < nwins {
        XGetWindowAttributes(dpy, *wins.offset(i as isize), &raw mut attr);
        if !(*wins.offset(i as isize) == (*s).bar_window
            || *wins.offset(i as isize) == (*s).key_window
            || *wins.offset(i as isize) == (*s).input_window
            || *wins.offset(i as isize) == (*s).frame_window
            || *wins.offset(i as isize) == (*s).help_window
            || attr.override_redirect == True)
        {
            win = find_window_in_list(*wins.offset(i as isize), &raw mut rp_mapped_window);
            if !win.is_null() {
                let mut frame_0: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
                if attr.map_state == IsViewable {
                    frame_0 = find_windows_frame(win);
                    if !frame_0.is_null() {
                        maximize(win);
                    } else {
                        hide_window(win);
                    }
                } else if attr.map_state == IsUnmapped
                    && get_state(win) == IconicState as ::core::ffi::c_long
                {
                    frame_0 = find_windows_frame(win);
                    if !frame_0.is_null() {
                        unhide_window(win);
                        maximize(win);
                    }
                }
            } else {
                win = find_window_in_list(*wins.offset(i as isize), &raw mut rp_unmapped_window);
                if !win.is_null() {
                    if attr.map_state == IsViewable {
                        map_window(win);
                    } else if attr.map_state == IsUnmapped
                        && get_state(win) == IconicState as ::core::ffi::c_long
                    {
                        map_window(win);
                        hide_window(win);
                    }
                } else {
                    win = add_to_window_list(s, *wins.offset(i as isize));
                    if attr.map_state == IsViewable
                        || attr.map_state == IsUnmapped
                            && get_state(win) == IconicState as ::core::ffi::c_long
                    {
                        map_window(win);
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
}
static mut tmpwm_error_raised: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn tmpwm_error_handler(
    mut d: *mut Display,
    mut e: *mut XErrorEvent,
) -> ::core::ffi::c_int {
    if (*e).request_code as ::core::ffi::c_int == X_ChangeWindowAttributes
        && (*e).error_code as ::core::ffi::c_int == BadAccess
    {
        tmpwm_error_raised += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn cmd_tmpwm(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut child: ::core::ffi::c_int = 0;
    let mut status: ::core::ffi::c_int = 0;
    let mut pid: ::core::ffi::c_int = 0;
    let mut old_handler: Option<
        unsafe extern "C" fn(*mut Display, *mut XErrorEvent) -> ::core::ffi::c_int,
    > = None;
    push_frame_undo(rp_current_screen);
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        XSelectInput(
            dpy,
            (*(*(dpy as _XPrivDisplay))
                .screens
                .offset((*cur_screen).screen_num as isize))
            .root,
            0 as ::core::ffi::c_long,
        );
        deactivate_screen(cur_screen);
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    ungrab_keys_all_wins();
    iter = rp_mapped_window.next;
    win = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    tmp = (*iter).next;
    while iter != &raw mut rp_mapped_window {
        unhide_window(win);
        maximize(win);
        XSelectInput(dpy, (*win).w, 0 as ::core::ffi::c_long);
        iter = tmp;
        win = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
        tmp = (*iter).next;
    }
    iter = rp_unmapped_window.next;
    win = ({
        let mut __mptr: *const list_head = iter;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    tmp = (*iter).next;
    while iter != &raw mut rp_unmapped_window {
        XSelectInput(dpy, (*win).w, 0 as ::core::ffi::c_long);
        iter = tmp;
        win = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
        tmp = (*iter).next;
    }
    XSync(dpy, False);
    set_sig_handler(SIGCHLD, SIG_DFL);
    pid = spawn(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<rp_frame>(),
    );
    loop {
        child =
            waitpid(pid as __pid_t, &raw mut status, 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        if !(child != -(1 as ::core::ffi::c_int) && child != pid) {
            break;
        }
    }
    set_sig_handler(
        SIGCHLD,
        Some(chld_handler as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
    );
    check_child_procs();
    old_handler = XSetErrorHandler(Some(
        tmpwm_error_handler
            as unsafe extern "C" fn(*mut Display, *mut XErrorEvent) -> ::core::ffi::c_int,
    ))
        as Option<unsafe extern "C" fn(*mut Display, *mut XErrorEvent) -> ::core::ffi::c_int>;
    loop {
        tmpwm_error_raised = 0 as ::core::ffi::c_int;
        cur_screen = ({
            let mut __mptr: *const list_head = rp_screens.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
        while &raw mut (*cur_screen).node != &raw mut rp_screens {
            XSelectInput(
                dpy,
                (*(*(dpy as _XPrivDisplay))
                    .screens
                    .offset((*cur_screen).screen_num as isize))
                .root,
                PropertyChangeMask
                    | ColormapChangeMask
                    | SubstructureRedirectMask
                    | SubstructureNotifyMask
                    | StructureNotifyMask,
            );
            XSync(dpy, False);
            cur_screen = ({
                let mut __mptr: *const list_head = (*cur_screen).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                    as *mut rp_screen
            }) as *mut rp_screen;
        }
        if tmpwm_error_raised != 0 {
            sleep(1 as ::core::ffi::c_uint);
        }
        if !(tmpwm_error_raised != 0) {
            break;
        }
    }
    XSetErrorHandler(old_handler as XErrorHandler);
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        activate_screen(cur_screen);
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        sync_wins(cur_screen);
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    grab_keys_all_wins();
    if !current_window().is_null() {
        set_active_window(current_window());
    } else {
        set_window_focus((*rp_current_screen).key_window);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_fselect(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    set_active_frame(
        (**args.offset(0 as ::core::ffi::c_int as isize)).arg.frame,
        1 as ::core::ffi::c_int,
    );
    if interactive != 0 {
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    } else {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*(**args.offset(0 as ::core::ffi::c_int as isize)).arg.frame).number,
        );
    };
}
unsafe extern "C" fn fdump(mut screen: *mut rp_screen) -> *mut ::core::ffi::c_char {
    let mut dump: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    dump = sbuf_new(0 as size_t);
    cur = ({
        let mut __mptr: *const list_head = (*screen).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*screen).frames {
        let mut frameset: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        frameset = frame_dump(cur, screen);
        sbuf_concat(dump, frameset);
        sbuf_concat(dump, b",\0" as *const u8 as *const ::core::ffi::c_char);
        free(frameset as *mut ::core::ffi::c_void);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    sbuf_chop(dump);
    return sbuf_free_struct(dump);
}
unsafe extern "C" fn cmd_fdump(
    mut interactively: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut dump: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        screen = rp_current_screen;
    } else {
        let mut snum: ::core::ffi::c_int = 0;
        snum = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
        if snum < 0 as ::core::ffi::c_int {
            return cmdret_new(
                RET_FAILURE,
                b"fdump: invalid negative screen number\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        } else {
            screen = screen_number(snum);
            if screen.is_null() {
                return cmdret_new(
                    RET_FAILURE,
                    b"fdump: screen %d not found\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    snum,
                );
            }
        }
    }
    dump = fdump(screen);
    ret = cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        dump,
    );
    free(dump as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn frestore(
    mut data: *mut ::core::ffi::c_char,
    mut s: *mut rp_screen,
) -> *mut cmdret {
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut d: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut new: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut fset: list_head = list_head {
        next: ::core::ptr::null::<list_head>() as *mut list_head,
        prev: ::core::ptr::null::<list_head>() as *mut list_head,
    };
    let mut max: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut nexttok: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    fset.next = &raw mut fset;
    fset.prev = &raw mut fset;
    d = xstrdup(data);
    token = strtok_r(
        d,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut nexttok,
    );
    if token.is_null() {
        free(d as *mut ::core::ffi::c_void);
        return cmdret_new(
            RET_FAILURE,
            b"frestore: invalid frame format\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    while !token.is_null() {
        new = frame_read(token, s);
        if new.is_null() {
            free(d as *mut ::core::ffi::c_void);
            return cmdret_new(
                RET_FAILURE,
                b"frestore: invalid frame format\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        list_add_tail(&raw mut (*new).node, &raw mut fset);
        token = strtok_r(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b",\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut nexttok,
        );
    }
    free(d as *mut ::core::ffi::c_void);
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        blank_frame(cur);
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    screen_free_nums(s);
    screen_restore_frameset(s, &raw mut fset);
    cur = ({
        let mut __mptr: *const list_head = (*s).frames.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut rp_frame
    }) as *mut rp_frame;
    while &raw mut (*cur).node != &raw mut (*s).frames {
        if numset_add_num((*s).frames_numset, (*cur).number) == 0 {
            (*cur).number = numset_request((*s).frames_numset);
        }
        if (*cur).last_access > max {
            (*s).current_frame = (*cur).number;
            max = (*cur).last_access;
        }
        if (*cur).win_number != EMPTY {
            set_frames_window(cur, find_window_number((*cur).win_number));
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
    }
    win = ({
        let mut __mptr: *const list_head = rp_mapped_window.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut rp_window
    }) as *mut rp_window;
    while &raw mut (*win).node != &raw mut rp_mapped_window {
        if (*win).frame_number != EMPTY {
            maximize(win);
            unhide_window(win);
        }
        win = ({
            let mut __mptr: *const list_head = (*win).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
                as *mut rp_window
        }) as *mut rp_window;
    }
    set_active_frame(current_frame(), 0 as ::core::ffi::c_int);
    update_bar(s);
    show_frame_indicator(0 as ::core::ffi::c_int);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_frestore(
    mut interactively: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    push_frame_undo(rp_current_screen);
    return frestore(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        rp_current_screen,
    );
}
unsafe extern "C" fn cmd_verbexec(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    marked_message_printf(
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        b"Running %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
    );
    spawn(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        0 as ::core::ffi::c_int,
        current_frame(),
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_winliststyle(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            if defaults.window_list_style != 0 {
                b"column\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"row\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
    if strcmp(
        b"column\0" as *const u8 as *const ::core::ffi::c_char,
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
    ) == 0
    {
        defaults.window_list_style = STYLE_COLUMN;
    } else if strcmp(
        b"row\0" as *const u8 as *const ::core::ffi::c_char,
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
    ) == 0
    {
        defaults.window_list_style = STYLE_ROW;
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"set winliststyle: invalid argument\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gnext(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    set_current_group(group_next_group());
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gprev(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    set_current_group(group_prev_group());
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gother(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    set_current_group(group_last_group());
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gnew(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if !groups_find_group_by_name(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        1 as ::core::ffi::c_int,
    )
    .is_null()
    {
        return cmdret_new(
            RET_FAILURE,
            b"gnew: group already exists\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    set_current_group(group_add_new_group(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
    ));
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gnewbg(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if !groups_find_group_by_name(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        1 as ::core::ffi::c_int,
    )
    .is_null()
    {
        return cmdret_new(
            RET_FAILURE,
            b"gnewbg: group already exists\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    group_add_new_group((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gnumber(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut old_number: ::core::ffi::c_int = 0;
    let mut new_number: ::core::ffi::c_int = 0;
    let mut other_g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    let mut g_numset: *mut numset = group_get_numset();
    new_number = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    if !(*args.offset(1 as ::core::ffi::c_int as isize)).is_null() {
        g = groups_find_group_by_number(
            (**args.offset(1 as ::core::ffi::c_int as isize)).arg.number,
        );
    } else {
        g = rp_current_group;
    }
    if new_number >= 0 as ::core::ffi::c_int && !g.is_null() {
        other_g = groups_find_group_by_number(new_number);
        if !other_g.is_null() {
            old_number = (*g).number;
            (*other_g).number = old_number;
            group_resort_group(other_g);
        } else {
            numset_release(g_numset, (*g).number);
        }
        (*g).number = new_number;
        numset_add_num(g_numset, new_number);
        group_resort_group(g);
        update_group_names(rp_current_screen);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_grename(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if !groups_find_group_by_name(
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        1 as ::core::ffi::c_int,
    )
    .is_null()
    {
        return cmdret_new(
            RET_FAILURE,
            b"grename: duplicate group name\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    group_rename(
        rp_current_group,
        (**args.offset(0 as ::core::ffi::c_int as isize)).string,
    );
    update_group_names(rp_current_screen);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gselect(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    g = find_group((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    if !g.is_null() {
        set_current_group(g);
    } else {
        return cmd_groups(interactive, ::core::ptr::null_mut::<*mut cmdarg>());
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_groups(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut group_list: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut dummy: ::core::ffi::c_int = 0;
    let mut s: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    if interactive != 0 {
        s = rp_current_screen;
        if hide_bar(s) == 0 || defaults.bar_timeout > 0 as ::core::ffi::c_int {
            show_group_bar(s);
        }
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    } else {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        group_list = sbuf_new(0 as size_t);
        get_group_list(
            b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            group_list,
            &raw mut dummy,
            &raw mut dummy,
        );
        ret = cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sbuf_get(group_list),
        );
        sbuf_free(group_list);
        return ret;
    };
}
unsafe extern "C" fn cmd_gmove(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if current_window().is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"gmove: no focused window\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    group_move_window(
        (**args.offset(0 as ::core::ffi::c_int as isize)).arg.group,
        current_window(),
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_gmerge(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    groups_merge(
        (**args.offset(0 as ::core::ffi::c_int as isize)).arg.group,
        rp_current_group,
    );
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_addhook(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut hook: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut cmd: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    hook = hook_lookup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    if hook.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"addhook: unknown hook '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        );
    }
    cmd = sbuf_new(0 as size_t);
    sbuf_copy(
        cmd,
        (**args.offset(1 as ::core::ffi::c_int as isize)).string,
    );
    hook_add(hook, cmd);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_remhook(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cmd: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    cmd = sbuf_new(0 as size_t);
    sbuf_copy(
        cmd,
        (**args.offset(1 as ::core::ffi::c_int as isize)).string,
    );
    hook_remove(
        (**args.offset(0 as ::core::ffi::c_int as isize)).arg.hook,
        cmd,
    );
    sbuf_free(cmd);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_listhook(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut buffer: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut hook: *mut list_head = ::core::ptr::null_mut::<list_head>();
    let mut cur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    hook = hook_lookup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    if hook.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"listhook: unknown hook '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        );
    }
    if list_empty(hook) != 0 {
        return cmdret_new(
            RET_FAILURE,
            b" Nothing defined for %s \0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        );
    }
    buffer = sbuf_new(0 as size_t);
    cur = ({
        let mut __mptr: *const list_head = (*hook).next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut sbuf
    }) as *mut sbuf;
    while &raw mut (*cur).node != hook {
        sbuf_printf_concat(
            buffer,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sbuf_get(cur),
        );
        if (*cur).node.next != hook {
            sbuf_printf_concat(
                buffer,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
    }
    ret = cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        sbuf_get(buffer),
    );
    sbuf_free(buffer);
    return ret;
}
unsafe extern "C" fn cmd_gdelete(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut g: *mut rp_group = ::core::ptr::null_mut::<rp_group>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        g = rp_current_group;
    } else {
        g = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.group;
    }
    match group_delete_group(g) {
        GROUP_DELETE_GROUP_OK => {}
        GROUP_DELETE_GROUP_NONEMPTY => {
            return cmdret_new(
                RET_FAILURE,
                b"gdelete: non-empty group\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        GROUP_DELETE_LAST_GROUP => {
            return cmdret_new(
                RET_FAILURE,
                b"gdelete: cannot delete the sole group\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        _ => {
            return cmdret_new(
                RET_FAILURE,
                b"gdelete: unknown return code (this shouldn't happen)\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_readkey(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut keysym_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut key_action: *mut rp_action = ::core::ptr::null_mut::<rp_action>();
    let mut keysym: KeySym = 0;
    let mut mod_0: ::core::ffi::c_uint = 0;
    let mut rat_grabbed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    map = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.keymap;
    if defaults.wait_for_key_cursor != 0 {
        grab_rat();
        rat_grabbed = 1 as ::core::ffi::c_int;
    }
    read_single_key(
        &raw mut keysym,
        &raw mut mod_0,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    );
    if rat_grabbed != 0 {
        ungrab_rat();
    }
    key_action = find_keybinding(keysym, x11_mask_to_rp_mask(mod_0), map);
    if !key_action.is_null() {
        return command(1 as ::core::ffi::c_int, (*key_action).data);
    } else {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        keysym_name = keysym_to_string(keysym, x11_mask_to_rp_mask(mod_0));
        ret = cmdret_new(
            RET_FAILURE,
            b"readkey: unbound key '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            keysym_name,
        );
        free(keysym_name as *mut ::core::ffi::c_void);
        return ret;
    };
}
unsafe extern "C" fn cmd_newkmap(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    map = find_keymap((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    if !map.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"newkmap: keymap '%s' already exists\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        );
    }
    map = keymap_new((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    list_add_tail(&raw mut (*map).node, &raw mut rp_keymaps);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_delkmap(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut top: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    let mut root: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    top = find_keymap(defaults.top_kmap);
    root = find_keymap(ROOT_KEYMAP.as_ptr() as *mut ::core::ffi::c_char);
    map = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.keymap;
    if map == root || map == top {
        return cmdret_new(
            RET_FAILURE,
            b"delkmap: cannot delete keymap '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (**args.offset(0 as ::core::ffi::c_int as isize)).string,
        );
    }
    list_del(&raw mut (*map).node);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn set_framesels(mut args: *mut *mut cmdarg) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.frame_selectors,
        );
    }
    free(defaults.frame_selectors as *mut ::core::ffi::c_void);
    defaults.frame_selectors = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_set(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        let mut s: *mut sbuf = sbuf_new(0 as size_t);
        let mut cur: *mut set_var = ::core::ptr::null_mut::<set_var>();
        let mut last: *mut set_var = ::core::ptr::null_mut::<set_var>();
        last = ({
            let mut __mptr: *const list_head = set_vars.prev;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut set_var
        }) as *mut set_var;
        if &raw mut (*last).node == &raw mut set_vars {
            last = ::core::ptr::null_mut::<set_var>();
        }
        cur = ({
            let mut __mptr: *const list_head = set_vars.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut set_var
        }) as *mut set_var;
        while &raw mut (*cur).node != &raw mut set_vars {
            let mut r: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
            r = (*cur).set_fn.expect("non-null function pointer")(args);
            sbuf_printf_concat(
                s,
                b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                (*cur).var,
                (*r).output,
            );
            if cur != last {
                sbuf_concat(s, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            cmdret_free(r);
            cur = ({
                let mut __mptr: *const list_head = (*cur).node.next;
                (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                    as *mut set_var
            }) as *mut set_var;
        }
        ret = cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sbuf_get(s),
        );
        sbuf_free(s);
        return ret;
    } else {
        let mut scur: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
        let mut acur: *mut cmdarg = ::core::ptr::null_mut::<cmdarg>();
        let mut iter: *mut list_head = ::core::ptr::null_mut::<list_head>();
        let mut tmp: *mut list_head = ::core::ptr::null_mut::<list_head>();
        let mut head: list_head = list_head {
            next: ::core::ptr::null::<list_head>() as *mut list_head,
            prev: ::core::ptr::null::<list_head>() as *mut list_head,
        };
        let mut arglist: list_head = list_head {
            next: ::core::ptr::null::<list_head>() as *mut list_head,
            prev: ::core::ptr::null::<list_head>() as *mut list_head,
        };
        let mut i: ::core::ffi::c_int = 0;
        let mut nargs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut raw: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut parsed_args: ::core::ffi::c_int = 0;
        let mut result: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        let mut cmdargs: *mut *mut cmdarg = ::core::ptr::null_mut::<*mut cmdarg>();
        let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        arglist.next = &raw mut arglist;
        arglist.prev = &raw mut arglist;
        head.next = &raw mut head;
        head.prev = &raw mut head;
        i = 0 as ::core::ffi::c_int;
        while i
            < (*(**args.offset(0 as ::core::ffi::c_int as isize))
                .arg
                .variable)
                .nargs
        {
            if (*(*(**args.offset(0 as ::core::ffi::c_int as isize))
                .arg
                .variable)
                .args
                .offset(i as isize))
            .type_0
                == arg_REST as ::core::ffi::c_int
                || (*(*(**args.offset(0 as ::core::ffi::c_int as isize))
                    .arg
                    .variable)
                    .args
                    .offset(i as isize))
                .type_0
                    == arg_COMMAND as ::core::ffi::c_int
                || (*(*(**args.offset(0 as ::core::ffi::c_int as isize))
                    .arg
                    .variable)
                    .args
                    .offset(i as isize))
                .type_0
                    == arg_SHELLCMD as ::core::ffi::c_int
                || (*(*(**args.offset(0 as ::core::ffi::c_int as isize))
                    .arg
                    .variable)
                    .args
                    .offset(i as isize))
                .type_0
                    == arg_RAW as ::core::ffi::c_int
            {
                raw = 1 as ::core::ffi::c_int;
                nargs = i;
                break;
            } else {
                i += 1;
            }
        }
        if !(*args.offset(1 as ::core::ffi::c_int as isize)).is_null() {
            input = xstrdup((**args.offset(1 as ::core::ffi::c_int as isize)).string);
        } else {
            input = xstrdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
        }
        result = parse_args(input, &raw mut head, nargs, raw);
        free(input as *mut ::core::ffi::c_void);
        if result.is_null() {
            result = parsed_input_to_args(
                (*(**args.offset(0 as ::core::ffi::c_int as isize))
                    .arg
                    .variable)
                    .nargs,
                (*(**args.offset(0 as ::core::ffi::c_int as isize))
                    .arg
                    .variable)
                    .args,
                &raw mut head,
                &raw mut arglist,
                &raw mut parsed_args,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            if result.is_null() {
                if list_size(&raw mut arglist) > 0 as ::core::ffi::c_int
                    && list_size(&raw mut arglist)
                        < (*(**args.offset(0 as ::core::ffi::c_int as isize))
                            .arg
                            .variable)
                            .nargs
                {
                    result = cmdret_new(
                        RET_FAILURE,
                        b"not enough arguments.\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                } else if list_size(&raw mut head)
                    > (*(**args.offset(0 as ::core::ffi::c_int as isize))
                        .arg
                        .variable)
                        .nargs
                {
                    result = cmdret_new(
                        RET_FAILURE,
                        b"too many arguments.\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                } else {
                    cmdargs = arg_array(&raw mut arglist);
                    result = (*(**args.offset(0 as ::core::ffi::c_int as isize))
                        .arg
                        .variable)
                        .set_fn
                        .expect("non-null function pointer")(cmdargs);
                    free(cmdargs as *mut ::core::ffi::c_void);
                }
            }
        }
        iter = head.next;
        scur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut sbuf
        }) as *mut sbuf;
        tmp = (*iter).next;
        while iter != &raw mut head {
            sbuf_free(scur);
            iter = tmp;
            scur = ({
                let mut __mptr: *const list_head = iter;
                (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                    as *mut sbuf
            }) as *mut sbuf;
            tmp = (*iter).next;
        }
        iter = arglist.next;
        acur = ({
            let mut __mptr: *const list_head = iter;
            (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                as *mut cmdarg
        }) as *mut cmdarg;
        tmp = (*iter).next;
        while iter != &raw mut arglist {
            arg_free(acur);
            iter = tmp;
            acur = ({
                let mut __mptr: *const list_head = iter;
                (__mptr as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
                    as *mut cmdarg
            }) as *mut cmdarg;
            tmp = (*iter).next;
        }
        return result;
    };
}
unsafe extern "C" fn cmd_sfdump(
    mut interactively: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut screen_suffix: [::core::ffi::c_char; 16] = [0; 16];
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut dump: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut cur_frame: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    dump = sbuf_new(0 as size_t);
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        snprintf(
            &raw mut screen_suffix as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
            b" %d,\0" as *const u8 as *const ::core::ffi::c_char,
            (*cur_screen).number,
        );
        cur_frame = ({
            let mut __mptr: *const list_head = (*cur_screen).frames.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame
        }) as *mut rp_frame;
        while &raw mut (*cur_frame).node != &raw mut (*cur_screen).frames {
            let mut frameset: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            frameset = frame_dump(cur_frame, cur_screen);
            sbuf_concat(dump, frameset);
            sbuf_concat(dump, &raw mut screen_suffix as *mut ::core::ffi::c_char);
            free(frameset as *mut ::core::ffi::c_void);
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
    sbuf_chop(dump);
    ret = cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        sbuf_get(dump),
    );
    sbuf_free(dump);
    return ret;
}
unsafe extern "C" fn cmd_sfrestore(
    mut interactively: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut copy: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    let mut out_of_screen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut restored: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*screen).node != &raw mut rp_screens {
        sbuf_free((*screen).scratch_buffer);
        (*screen).scratch_buffer = sbuf_new(0 as size_t);
        screen = ({
            let mut __mptr: *const list_head = (*screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    copy = xstrdup((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    token = strtok(copy, b",\0" as *const u8 as *const ::core::ffi::c_char);
    if token.is_null() {
        free(copy as *mut ::core::ffi::c_void);
        return cmdret_new(
            RET_FAILURE,
            b"sfrestore: invalid frame format\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    while !token.is_null() {
        let mut snum: ::core::ffi::c_int = 0;
        ptr = token;
        while *ptr as ::core::ffi::c_int != ')' as i32 {
            ptr = ptr.offset(1);
        }
        ptr = ptr.offset(1);
        snum = string_to_positive_int(ptr);
        screen = screen_number(snum);
        if !screen.is_null() {
            *ptr = '\0' as i32 as ::core::ffi::c_char;
            sbuf_concat((*screen).scratch_buffer, token);
            sbuf_concat(
                (*screen).scratch_buffer,
                b",\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            out_of_screen += 1;
        }
        token = strtok(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b",\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    free(copy as *mut ::core::ffi::c_void);
    screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*screen).node != &raw mut rp_screens {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        if !(strlen(sbuf_get((*screen).scratch_buffer)) == 0 as size_t) {
            push_frame_undo(screen);
            ret = frestore(sbuf_get((*screen).scratch_buffer), screen);
            if (*ret).success != 0 {
                restored += 1;
            }
            cmdret_free(ret);
            sbuf_free((*screen).scratch_buffer);
            (*screen).scratch_buffer = ::core::ptr::null_mut::<sbuf>();
        }
        screen = ({
            let mut __mptr: *const list_head = (*screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    if out_of_screen == 0 {
        return cmdret_new(
            RET_SUCCESS,
            b"screens restored: %d\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            restored,
        );
    } else {
        return cmdret_new(
            RET_SUCCESS,
            b"screens restored: %d, frames out of screen: %d\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            restored,
            out_of_screen,
        );
    };
}
unsafe extern "C" fn cmd_sdump(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut s: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut tmp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut cur_screen: *mut rp_screen = ::core::ptr::null_mut::<rp_screen>();
    s = sbuf_new(0 as size_t);
    cur_screen = ({
        let mut __mptr: *const list_head = rp_screens.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
            as *mut rp_screen
    }) as *mut rp_screen;
    while &raw mut (*cur_screen).node != &raw mut rp_screens {
        tmp = screen_dump(cur_screen);
        sbuf_concat(s, tmp);
        sbuf_concat(s, b",\0" as *const u8 as *const ::core::ffi::c_char);
        free(tmp as *mut ::core::ffi::c_void);
        cur_screen = ({
            let mut __mptr: *const list_head = (*cur_screen).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(176 as ::core::ffi::c_ulong as isize))
                as *mut rp_screen
        }) as *mut rp_screen;
    }
    sbuf_chop(s);
    ret = cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        sbuf_get(s),
    );
    sbuf_free(s);
    return ret;
}
unsafe extern "C" fn set_maxundos(mut args: *mut *mut cmdarg) -> *mut cmdret {
    let mut cur: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        return cmdret_new(
            RET_SUCCESS,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            defaults.maxundos,
        );
    }
    if (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number < 0 as ::core::ffi::c_int {
        return cmdret_new(
            RET_FAILURE,
            b"set maxundos: %s\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            &raw const invalid_negative_arg as *const ::core::ffi::c_char,
        );
    }
    defaults.maxundos = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
    while list_size(&raw mut rp_frame_undos) > defaults.maxundos {
        cur = ({
            let mut __mptr: *const list_head = rp_frame_undos.prev;
            (__mptr as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
                as *mut rp_frame_undo
        }) as *mut rp_frame_undo;
        if &raw mut (*cur).node == &raw mut rp_frame_undos {
            cur = ::core::ptr::null_mut::<rp_frame_undo>();
        }
        del_frame_undo(cur);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_cnext(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut last: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    if cur.is_null() || (*cur).res_class.is_null() {
        return cmd_next(interactive, args);
    }
    last = group_prev_window(rp_current_group, cur);
    if !last.is_null() {
        win = group_next_window(rp_current_group, cur);
        while !win.is_null() {
            if !(*win).res_class.is_null() && strcmp((*cur).res_class, (*win).res_class) != 0 {
                set_active_window_force(win);
                return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
            }
            if win == last {
                break;
            }
            win = group_next_window(rp_current_group, win);
        }
    }
    return cmdret_new(
        RET_FAILURE,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        MESSAGE_NO_OTHER_WINDOW.as_ptr(),
    );
}
unsafe extern "C" fn cmd_cprev(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut last: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    if cur.is_null() || (*cur).res_class.is_null() {
        return cmd_next(interactive, args);
    }
    last = group_next_window(rp_current_group, cur);
    if !last.is_null() {
        win = group_prev_window(rp_current_group, cur);
        while !win.is_null() {
            if !(*win).res_class.is_null() && strcmp((*cur).res_class, (*win).res_class) != 0 {
                set_active_window_force(win);
                return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
            }
            if win == last {
                break;
            }
            win = group_prev_window(rp_current_group, win);
        }
    }
    return cmdret_new(
        RET_FAILURE,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        MESSAGE_NO_OTHER_WINDOW.as_ptr(),
    );
}
unsafe extern "C" fn cmd_inext(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut last: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    if cur.is_null() || (*cur).res_class.is_null() {
        return cmd_next(interactive, args);
    }
    last = group_prev_window(rp_current_group, cur);
    if !last.is_null() {
        win = group_next_window(rp_current_group, cur);
        while !win.is_null() {
            if !(*win).res_class.is_null() && strcmp((*cur).res_class, (*win).res_class) == 0 {
                set_active_window_force(win);
                return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
            }
            if win == last {
                break;
            }
            win = group_next_window(rp_current_group, win);
        }
    }
    return cmdret_new(
        RET_FAILURE,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        MESSAGE_NO_OTHER_WINDOW.as_ptr(),
    );
}
unsafe extern "C" fn cmd_iprev(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut last: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut win: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    if cur.is_null() || (*cur).res_class.is_null() {
        return cmd_next(interactive, args);
    }
    last = group_next_window(rp_current_group, cur);
    if !last.is_null() {
        win = group_prev_window(rp_current_group, cur);
        while !win.is_null() {
            if !(*win).res_class.is_null() && strcmp((*cur).res_class, (*win).res_class) == 0 {
                set_active_window_force(win);
                return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
            }
            if win == last {
                break;
            }
            win = group_prev_window(rp_current_group, win);
        }
    }
    return cmdret_new(
        RET_FAILURE,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        MESSAGE_NO_OTHER_WINDOW.as_ptr(),
    );
}
unsafe extern "C" fn cmd_cother(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut w: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    if !cur.is_null() {
        w = group_last_window_by_class(rp_current_group, (*cur).res_class);
    }
    if w.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_OTHER_WINDOW.as_ptr(),
        );
    } else {
        set_active_window_force(w);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_iother(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    let mut w: *mut rp_window = ::core::ptr::null_mut::<rp_window>();
    cur = current_window();
    if !cur.is_null() {
        w = group_last_window_by_class_complement(rp_current_group, (*cur).res_class);
    }
    if w.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            MESSAGE_NO_OTHER_WINDOW.as_ptr(),
        );
    } else {
        set_active_window_force(w);
    }
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_undo(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
    cur = pop_frame_undo();
    if cur.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"No more undo information available\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        ret = frestore((*cur).frames, (*cur).screen);
        return ret;
    };
}
unsafe extern "C" fn cmd_redo(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut cur: *mut rp_frame_undo = ::core::ptr::null_mut::<rp_frame_undo>();
    cur = pop_frame_redo();
    if cur.is_null() {
        return cmdret_new(
            RET_FAILURE,
            b"No more redo information available\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        ret = frestore((*cur).frames, (*cur).screen);
        return ret;
    };
}
unsafe extern "C" fn cmd_prompt(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    let mut output: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if (*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        output = get_input(
            MESSAGE_PROMPT_COMMAND.as_ptr() as *mut ::core::ffi::c_char,
            hist_PROMPT as ::core::ffi::c_int,
            Some(
                trivial_completions
                    as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
            ),
        );
    } else {
        let mut arg_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut prefix: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        arg_str = (**args.offset(0 as ::core::ffi::c_int as isize)).string;
        prefix = strchr(arg_str, ':' as i32);
        if !prefix.is_null() {
            let mut query: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
            prefix = prefix.offset(1);
            query = sbuf_new(prefix.offset_from(arg_str) as ::core::ffi::c_long as size_t);
            sbuf_nconcat(
                query,
                arg_str,
                prefix.offset_from(arg_str) as ::core::ffi::c_long as ::core::ffi::c_int,
            );
            output = get_more_input(
                sbuf_get(query),
                prefix,
                hist_PROMPT as ::core::ffi::c_int,
                BASIC,
                Some(
                    trivial_completions
                        as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
                ),
            );
            sbuf_free(query);
        } else {
            output = get_input(
                arg_str,
                hist_PROMPT as ::core::ffi::c_int,
                Some(
                    trivial_completions
                        as unsafe extern "C" fn(*mut ::core::ffi::c_char) -> *mut list_head,
                ),
            );
        }
    }
    if output.is_null() {
        return cmdret_new(RET_FAILURE, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    ret = cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        output,
    );
    free(output as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn cmd_describekey(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut keysym_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut key_action: *mut rp_action = ::core::ptr::null_mut::<rp_action>();
    let mut keysym: KeySym = 0;
    let mut mod_0: ::core::ffi::c_uint = 0;
    let mut rat_grabbed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut map: *mut rp_keymap = ::core::ptr::null_mut::<rp_keymap>();
    map = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.keymap;
    if defaults.wait_for_key_cursor != 0 {
        grab_rat();
        rat_grabbed = 1 as ::core::ffi::c_int;
    }
    read_single_key(
        &raw mut keysym,
        &raw mut mod_0,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as ::core::ffi::c_int,
    );
    if rat_grabbed != 0 {
        ungrab_rat();
    }
    key_action = find_keybinding(keysym, x11_mask_to_rp_mask(mod_0), map);
    if !key_action.is_null() {
        let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        keysym_name = keysym_to_string(keysym, x11_mask_to_rp_mask(mod_0));
        ret = cmdret_new(
            RET_SUCCESS,
            b"%s bound to '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            keysym_name,
            (*key_action).data,
        );
        free(keysym_name as *mut ::core::ffi::c_void);
        return ret;
    } else {
        let mut ret_0: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
        keysym_name = keysym_to_string(keysym, x11_mask_to_rp_mask(mod_0));
        ret_0 = cmdret_new(
            RET_SUCCESS,
            b"describekey: unbound key '%s'\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            keysym_name,
        );
        free(keysym_name as *mut ::core::ffi::c_void);
        return ret_0;
    };
}
unsafe extern "C" fn cmd_dedicate(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut f: *mut rp_frame = ::core::ptr::null_mut::<rp_frame>();
    f = current_frame();
    if f.is_null() {
        return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
    }
    if !(*args.offset(0 as ::core::ffi::c_int as isize)).is_null() {
        let mut dedicated: ::core::ffi::c_int = 0;
        dedicated = (**args.offset(0 as ::core::ffi::c_int as isize)).arg.number;
        if dedicated != 0 as ::core::ffi::c_int && dedicated != 1 as ::core::ffi::c_int {
            return cmdret_new(
                RET_FAILURE,
                b"Invalid \"dedicate\" value, use 0 or 1.\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        (*f).dedicated = dedicated as ::core::ffi::c_uint;
    } else {
        (*f).dedicated = ((*f).dedicated == 0) as ::core::ffi::c_int as ::core::ffi::c_uint;
    }
    return cmdret_new(
        RET_SUCCESS,
        b"Consider this frame %s.\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        if (*f).dedicated != 0 {
            b"chaste\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"promiscuous\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
}
unsafe extern "C" fn cmd_putsel(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    set_selection((**args.offset(0 as ::core::ffi::c_int as isize)).string);
    return cmdret_new(RET_SUCCESS, ::core::ptr::null_mut::<::core::ffi::c_char>());
}
unsafe extern "C" fn cmd_getsel(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut sel: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    sel = get_selection();
    if !sel.is_null() {
        ret = cmdret_new(
            RET_SUCCESS,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sel,
        );
        free(sel as *mut ::core::ffi::c_void);
        return ret;
    } else {
        return cmdret_new(
            RET_FAILURE,
            b"getsel: no X11 selection\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn cmd_commands(
    mut interactive: ::core::ffi::c_int,
    mut args: *mut *mut cmdarg,
) -> *mut cmdret {
    let mut sb: *mut sbuf = ::core::ptr::null_mut::<sbuf>();
    let mut cur: *mut user_command = ::core::ptr::null_mut::<user_command>();
    let mut ret: *mut cmdret = ::core::ptr::null_mut::<cmdret>();
    sb = sbuf_new(0 as size_t);
    cur = ({
        let mut __mptr: *const list_head = user_commands.next;
        (__mptr as *mut ::core::ffi::c_char).offset(-(40 as ::core::ffi::c_ulong as isize))
            as *mut user_command
    }) as *mut user_command;
    while &raw mut (*cur).node != &raw mut user_commands {
        sbuf_printf_concat(
            sb,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*cur).name,
        );
        cur = ({
            let mut __mptr: *const list_head = (*cur).node.next;
            (__mptr as *mut ::core::ffi::c_char).offset(-(40 as ::core::ffi::c_ulong as isize))
                as *mut user_command
        }) as *mut user_command;
    }
    sbuf_chop(sb);
    ret = cmdret_new(
        RET_SUCCESS,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        sbuf_get(sb),
    );
    sbuf_free(sb);
    return ret;
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const __LONG_MAX__: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
