use crate::platform::types::*;

#[repr(C)]
pub struct user_regs_struct {
    pub regs: [c_ulonglong; 31],
    pub sp: c_ulonglong,
    pub pc: c_ulonglong,
    pub pstate: c_ulonglong,
}

#[repr(C)]
pub struct user_fpsimd_struct {
    // AArch64 SIMD registers Q0-Q31 are 128 bits wide. Linux defines them as
    // `__uint128_t` in `struct user_fpsimd_state`; using `f64` here would halve
    // the struct size and corrupt ptrace register transfers.
    pub vregs: [u128; 32],
    pub fpsr: c_uint,
    pub fpcr: c_uint,
}

pub type elf_greg_t = c_ulong;
pub type elf_gregset_t = [c_ulong; 34];
pub type elf_fpregset_t = user_fpsimd_struct;

#[unsafe(no_mangle)]
pub extern "C" fn _cbindgen_export_aarch64_user(
    a: user_regs_struct,
    b: user_fpsimd_struct,
    c: elf_gregset_t,
    d: elf_greg_t,
    e: elf_fpregset_t,
) {
}
