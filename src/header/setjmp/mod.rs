//! `setjmp.h` implementation.
//!
//! See <https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/setjmp.h.html>.

use core::arch::global_asm;

use crate::platform::types::{c_int, c_ulonglong};

macro_rules! platform_specific {
    ($($rust_arch:expr,$c_arch:expr,$ext:expr;)+) => {
        $(
            #[cfg(target_arch = $rust_arch)]
            global_asm!(include_str!(concat!("impl/", $c_arch, "/setjmp.", $ext)));
            #[cfg(target_arch = $rust_arch)]
            global_asm!(include_str!(concat!("impl/", $c_arch, "/sigsetjmp.", $ext)));
            #[cfg(target_arch = $rust_arch)]
            global_asm!(include_str!(concat!("impl/", $c_arch, "/longjmp.", $ext)));
        )+
    }
}

platform_specific! {
    "aarch64","aarch64", "s";
    "x86","i386","s";
    "x86_64","x86_64","s";
    "riscv64", "riscv64", "s";
}

//Each platform has different sizes for sigjmp_buf
#[cfg(target_arch = "x86")]
pub const _JBLEN: usize = 6;
#[cfg(target_arch = "x86_64")]
pub const _JBLEN: usize = 8;
#[cfg(target_arch = "aarch64")]
pub const _JBLEN: usize = 34; // Value from ASM
#[cfg(target_arch = "riscv64")]
pub const _JBLEN: usize = 26; // Value from ASM
unsafe extern "C" {
    /// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/setjmp.html>.
    pub unsafe fn setjmp(env: *mut c_ulonglong) -> c_int;
    /// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/sigsetjmp.html>.
    pub unsafe fn sigsetjmp(env: *mut c_ulonglong, savemask: c_int) -> c_int;
    /// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/longjmp.html>.
    pub unsafe fn longjmp(env: *mut c_ulonglong, val: c_int);
}

/// See <https://pubs.opengroup.org/onlinepubs/9799919799/functions/siglongjmp.html>.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn siglongjmp(env: *mut c_ulonglong, val: c_int) {
    unsafe { longjmp(env, val) };
}
