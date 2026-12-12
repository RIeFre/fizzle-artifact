//! Extended attributes. With `passthroughfs` (the default) Fizzle's files are
//! the real files and their descriptors real descriptors, as for `stat` and
//! `fstat`, so these call the real functions. Without it Fizzle keeps no
//! attributes and answers as a filesystem without xattr support does.
//! (These were `unimplemented!()` panics, which the fuzzer reported as
//! crashes: ProFTPD's mod_copy lists a copied file's attributes.)

use crate::{errno::Errno, hook_macros};

hook_macros::hook! {
    unsafe fn getxattr(
        path: *const libc::c_char,
        name: *const libc::c_char,
        value: *mut libc::c_void,
        size: libc::size_t
    ) -> libc::ssize_t => fizzle_getxattr(_ctx) {
        crate::strace!("getxattr(path={:?}, name={:?}, value={:?}, size={:?}) -> ...", path, name, value, size);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::getxattr(path, name, value, size) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn lgetxattr(
        path: *const libc::c_char,
        name: *const libc::c_char,
        value: *mut libc::c_void,
        size: libc::size_t
    ) -> libc::ssize_t => fizzle_lgetxattr(_ctx) {
        crate::strace!("lgetxattr(path={:?}, name={:?}, value={:?}, size={:?}) -> ...", path, name, value, size);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::lgetxattr(path, name, value, size) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn fgetxattr(
        fd: libc::c_int,
        name: *const libc::c_char,
        value: *mut libc::c_void,
        size: libc::size_t
    ) -> libc::ssize_t => fizzle_fgetxattr(_ctx) {
        crate::strace!("fgetxattr(fd={:?}, name={:?}, value={:?}, size={:?}) -> ...", fd, name, value, size);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::fgetxattr(fd, name, value, size) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn setxattr(
        path: *const libc::c_char,
        name: *const libc::c_char,
        value: *const libc::c_void,
        size: libc::size_t,
        flags: libc::c_int
    ) -> libc::c_int => fizzle_setxattr(_ctx) {
        crate::strace!("setxattr(path={:?}, name={:?}, value={:?}, size={:?}, flags={:?}) -> ...", path, name, value, size, flags);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::setxattr(path, name, value, size, flags) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn lsetxattr(
        path: *const libc::c_char,
        name: *const libc::c_char,
        value: *const libc::c_void,
        size: libc::size_t,
        flags: libc::c_int
    ) -> libc::c_int => fizzle_lsetxattr(_ctx) {
        crate::strace!("lsetxattr(path={:?}, name={:?}, value={:?}, size={:?}, flags={:?}) -> ...", path, name, value, size, flags);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::lsetxattr(path, name, value, size, flags) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn fsetxattr(
        fd: libc::c_int,
        name: *const libc::c_char,
        value: *const libc::c_void,
        size: libc::size_t,
        flags: libc::c_int
    ) -> libc::c_int => fizzle_fsetxattr(_ctx) {
        crate::strace!("fsetxattr(fd={:?}, name={:?}, value={:?}, size={:?}, flags={:?}) -> ...", fd, name, value, size, flags);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::fsetxattr(fd, name, value, size, flags) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn listxattr(
        path: *const libc::c_char,
        list: *mut libc::c_char,
        size: libc::size_t
    ) -> libc::ssize_t => fizzle_listxattr(_ctx) {
        crate::strace!("listxattr(path={:?}, list={:?}, size={:?}) -> ...", path, list, size);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::listxattr(path, list, size) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn llistxattr(
        path: *const libc::c_char,
        list: *mut libc::c_char,
        size: libc::size_t
    ) -> libc::ssize_t => fizzle_llistxattr(_ctx) {
        crate::strace!("llistxattr(path={:?}, list={:?}, size={:?}) -> ...", path, list, size);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::llistxattr(path, list, size) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn flistxattr(
        fd: libc::c_int,
        list: *mut libc::c_char,
        size: libc::size_t
    ) -> libc::ssize_t => fizzle_flistxattr(_ctx) {
        crate::strace!("flistxattr(fd={:?}, list={:?}, size={:?}) -> ...", fd, list, size);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::flistxattr(fd, list, size) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn removexattr(
        path: *const libc::c_char,
        name: *const libc::c_char
    ) -> libc::c_int => fizzle_removexattr(_ctx) {
        crate::strace!("removexattr(path={:?}, name={:?}) -> ...", path, name);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::removexattr(path, name) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn lremovexattr(
        path: *const libc::c_char,
        name: *const libc::c_char
    ) -> libc::c_int => fizzle_lremovexattr(_ctx) {
        crate::strace!("lremovexattr(path={:?}, name={:?}) -> ...", path, name);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::lremovexattr(path, name) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}

hook_macros::hook! {
    unsafe fn fremovexattr(
        fd: libc::c_int,
        name: *const libc::c_char
    ) -> libc::c_int => fizzle_fremovexattr(_ctx) {
        crate::strace!("fremovexattr(fd={:?}, name={:?}) -> ...", fd, name);

        if cfg!(feature = "passthroughfs") {
            return unsafe { libc::fremovexattr(fd, name) };
        }

        Errno::EOPNOTSUPP.set_errno();
        -1
    }
}
