// Uses code from `redhook` project, available under BSD 2-Clause License

#[link(name = "dl")]
unsafe extern "C" {
    unsafe fn dlsym(
        handle: *const libc::c_void,
        symbol: *const libc::c_char,
    ) -> *const libc::c_void;
}

unsafe extern "C" {
    static __start_fizzle_resolvers: unsafe extern "C" fn();
    static __stop_fizzle_resolvers: unsafe extern "C" fn();
}

/// Resolve the real function of every hook (see `hook!`).
pub fn resolve_all() {
    unsafe {
        let mut resolver = &raw const __start_fizzle_resolvers;
        let end = &raw const __stop_fizzle_resolvers;
        while resolver < end {
            (*resolver)();
            resolver = resolver.add(1);
        }
    }
}

/// glibc keeps a pre-2.3.2 compatibility `pthread_cond_*` family, and an
/// unversioned dlsym(RTLD_NEXT) from libfizzle can return it. The old
/// pthread_cond_init rejects a CLOCK_MONOTONIC attribute (libsrt's
/// constructor, loaded by OwnTone, threw on it). Ask for the current version
/// first.
unsafe fn dlsym_next_raw(symbol: &'static str) -> *const libc::c_void {
    let name = symbol.as_ptr().cast::<libc::c_char>();
    if symbol.starts_with("pthread_cond_") {
        let ptr = libc::dlvsym(libc::RTLD_NEXT, name, c"GLIBC_2.3.2".as_ptr());
        if !ptr.is_null() {
            return ptr;
        }
    }
    dlsym(libc::RTLD_NEXT, name).cast::<libc::c_void>()
}

/// Like `dlsym_next`, but returns null for a symbol the next objects lack.
pub unsafe fn dlsym_next_opt(symbol: &'static str) -> *const u8 {
    dlsym_next_raw(symbol).cast::<u8>()
}

pub unsafe fn dlsym_next(symbol: &'static str) -> *const u8 {
    let ptr = dlsym_next_raw(symbol);
    assert!(
        !ptr.is_null(),
        "dlsym: unable to find underlying function for {}",
        symbol
    );
    ptr.cast::<u8>()
}

macro_rules! hook {
    (unsafe fn $real_fn:ident ( $($v:ident : $t:ty),* ) -> $r:ty => $hook_fn:ident ( $state:ident ) $body:block) => {
        #[allow(non_camel_case_types)]
        pub struct $real_fn {__private_field: ()}
        #[allow(non_upper_case_globals)]
        static $real_fn: $real_fn = $real_fn {__private_field: ()};

        impl $real_fn {
            fn get(&self) -> unsafe extern "C" fn ( $($v : $t),* ) -> $r {
                use crate::cell::SequentialRefCell;

                static REAL: SequentialRefCell<*const u8> = SequentialRefCell::new(std::ptr::null());

                unsafe {
                    std::mem::transmute(
                        if (*REAL.as_ptr()).is_null() {
                            let ptr = crate::hook_macros::ld_preload::dlsym_next(concat!(stringify!($real_fn), "\0"));
                            *REAL.as_ptr() = ptr;
                            ptr
                        } else {
                            *REAL.as_ptr()
                        }
                    )
                }
            }

            #[no_mangle]
            pub unsafe extern "C" fn $real_fn ( $($v : $t),* ) -> $r {
                let Some($state) = crate::hooks::pre_hook() else {
                    return $real_fn.get() ( $($v),* )
                };

                let res = $hook_fn ( $state, $($v),*);
                crate::hooks::post_hook();
                res
            }
        }

        pub unsafe fn $hook_fn ( #[allow(unused_mut)] mut $state: $crate::scheduler::FizzleSingleton, $($v : $t),*) -> $r {
            $body
        }

        // Register a resolver for the real function; `resolve_all` runs them
        // at Fizzle's first hooked call. Resolved lazily instead, the first
        // call can come from inside an ASan allocator lock (for example
        // clock_gettime), and dlsym's free of a pending error string then
        // deadlocks on that lock. Symbols this libc lacks stay lazy.
        const _: () = {
            #[used(linker)]
            #[link_section = "fizzle_resolvers"]
            static RESOLVER: unsafe extern "C" fn() = {
                unsafe extern "C" fn resolve_early() {
                    if !crate::hook_macros::ld_preload::dlsym_next_opt(concat!(stringify!($real_fn), "\0")).is_null() {
                        let _ = $real_fn.get();
                    }
                }
                resolve_early
            };
        };
    };

    // Handle case where function signature has no return type
    (unsafe fn $real_fn:ident ( $($v:ident : $t:ty),* ) => $hook_fn:ident ( $state:ident ) $body:block) => {
        $crate::hook! { unsafe fn $real_fn ( $($v : $t),* ) -> () => $hook_fn ( $state ) $body }
    };
}

pub(crate) use hook;

macro_rules! real {
    ($real_fn:ident) => {
        $real_fn.get()
    };
}

pub(crate) use real;

macro_rules! resolve {
    ($res:ident <= $real_fn:ident ( $($v:ident : $t:ty),* ) -> $r:ty) => {
        #[allow(non_camel_case_types)]
        pub struct $real_fn {__private_field: ()}
        #[allow(non_upper_case_globals)]
        static $real_fn: $real_fn = $real_fn {__private_field: ()};

        impl $real_fn {
            fn get(&self) -> unsafe extern "C" fn ( $($t),* ) -> $r {
                use crate::cell::SequentialRefCell;

                static REAL: SequentialRefCell<*const u8> = SequentialRefCell::new(std::ptr::null());

                unsafe {
                    std::mem::transmute(
                        if (*REAL.as_ptr()).is_null() {
                            let ptr = crate::hook_macros::ld_preload::dlsym_next(concat!(stringify!($real_fn), "\0"));
                            *REAL.as_ptr() = ptr;
                            ptr
                        } else {
                            *REAL.as_ptr()
                        }
                    )
                }
            }
        }

        $res = $real_fn.get() ( $($v),* );
    };

    // Handle case where function signature has no return type
    ($res:ident <= $real_fn:ident ( $($v:ident : $t:ty),* )) => {
        $crate::hook! { $real_fn ( $($v : $t),* ) -> ()}
    };
}

pub(crate) use resolve;

pub fn real_syscall() -> extern "C" fn(libc::c_long, ...) -> libc::c_long {
    use crate::cell::SequentialRefCell;

    static REAL: SequentialRefCell<*const u8> = SequentialRefCell::new(std::ptr::null());

    unsafe {
        std::mem::transmute(
            if (*REAL.as_ptr()).is_null() {
                let ptr = crate::hook_macros::ld_preload::dlsym_next("syscall\0");
                *REAL.as_ptr() = ptr;
                ptr
            } else {
                *REAL.as_ptr()
            }
        )
    }
}

pub fn real_fcntl() -> extern "C" fn(libc::c_int, libc::c_int, ...) -> libc::c_int {
    use crate::cell::SequentialRefCell;

    static REAL: SequentialRefCell<*const u8> = SequentialRefCell::new(std::ptr::null());

    unsafe {
        std::mem::transmute(
            if (*REAL.as_ptr()).is_null() {
                let ptr = crate::hook_macros::ld_preload::dlsym_next("fcntl\0");
                *REAL.as_ptr() = ptr;
                ptr
            } else {
                *REAL.as_ptr()
            }
        )
    }
}
