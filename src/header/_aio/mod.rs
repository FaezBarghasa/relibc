//! `aio.h` implementation.
//!
//! See <https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/aio.h.html>.

use crate::{
<<<<<<< HEAD
    header::{errno::ENOSYS, signal::sigevent, time::timespec},
    platform::{self, types::*},
=======
    header::{signal::sigevent, time::timespec},
    platform::types::{c_int, c_void, size_t, ssize_t},
>>>>>>> upstream/master
};

/// See <https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/aio.h.html>.
pub struct aiocb {
    pub aio_fildes: c_int,
    pub aio_lio_opcode: c_int,
    pub aio_reqprio: c_int,
    pub aio_buf: *mut c_void,
    pub aio_nbytes: size_t,
    pub aio_sigevent: sigevent,
}

<<<<<<< HEAD
/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS`.
// #[unsafe(no_mangle)]
pub extern "C" fn aio_read(_aiocbp: *mut aiocb) -> c_int {
    platform::ERRNO.set(ENOSYS);
    -1
}

/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS`.
// #[unsafe(no_mangle)]
pub extern "C" fn aio_write(_aiocbp: *mut aiocb) -> c_int {
    platform::ERRNO.set(ENOSYS);
    -1
}

/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS`.
// #[unsafe(no_mangle)]
pub extern "C" fn lio_listio(
    _mode: c_int,
    _list: *const *const aiocb,
    _nent: c_int,
    _sig: *mut sigevent,
=======
/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/aio_read.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn aio_read(aiocbp: *mut aiocb) -> c_int {
    unimplemented!();
}

/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/aio_write.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn aio_write(aiocbp: *mut aiocb) -> c_int {
    unimplemented!();
}

/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/lio_listio.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn lio_listio(
    mode: c_int,
    list: *const *const aiocb,
    nent: c_int,
    sig: *mut sigevent,
>>>>>>> upstream/master
) -> c_int {
    platform::ERRNO.set(ENOSYS);
    -1
}

<<<<<<< HEAD
/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS`.
// #[unsafe(no_mangle)]
pub extern "C" fn aio_error(_aiocbp: *const aiocb) -> c_int {
    platform::ERRNO.set(ENOSYS);
    -1
}

/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS` cast to `usize::MAX`.
// #[unsafe(no_mangle)]
pub extern "C" fn aio_return(_aiocbp: *mut aiocb) -> usize {
    platform::ERRNO.set(ENOSYS);
    usize::MAX
}

/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS`.
// #[unsafe(no_mangle)]
pub extern "C" fn aio_cancel(_fildes: c_int, _aiocbp: *mut aiocb) -> c_int {
    platform::ERRNO.set(ENOSYS);
    -1
}

/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS`.
// #[unsafe(no_mangle)]
pub extern "C" fn aio_suspend(
    _list: *const *const aiocb,
    _nent: c_int,
    _timeout: *const timespec,
=======
/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/aio_error.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn aio_error(aiocbp: *const aiocb) -> c_int {
    unimplemented!();
}

/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/aio_return.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn aio_return(aiocbp: *mut aiocb) -> ssize_t {
    unimplemented!();
}

/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/aio_cancel.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn aio_cancel(fildes: c_int, aiocbp: *mut aiocb) -> c_int {
    unimplemented!();
}

/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/aio_suspend.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn aio_suspend(
    list: *const *const aiocb,
    nent: c_int,
    timeout: *const timespec,
>>>>>>> upstream/master
) -> c_int {
    platform::ERRNO.set(ENOSYS);
    -1
}

<<<<<<< HEAD
/// Asynchronous I/O is not implemented on Redox. Returns `ENOSYS`.
// #[unsafe(no_mangle)]
pub extern "C" fn aio_fsync(_operation: c_int, _aiocbp: *mut aiocb) -> c_int {
    platform::ERRNO.set(ENOSYS);
    -1
=======
/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/aio_fsync.html>.
// #[unsafe(no_mangle)]
#[expect(unused_variables, reason = "function not yet implemented")]
pub unsafe extern "C" fn aio_fsync(operation: c_int, aiocbp: *mut aiocb) -> c_int {
    unimplemented!();
>>>>>>> upstream/master
}
