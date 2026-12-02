<<<<<<< HEAD
// ld_so/src/lib.rs
//! The Relibc User-Space Dynamic Linker (ld.so)
//!
//! This crate implements the ELF dynamic linking process for Redox and Linux.
//! It is a freestanding Pure Rust library that bootstraps itself.
=======
#![no_std]
#![feature(linkage)]
#![deny(unsafe_op_in_unsafe_fn)]
>>>>>>> upstream/master

#![no_std]
#![feature(naked_functions)]
#![feature(core_intrinsics)]
//#![feature(link_args)]
#![allow(clippy::missing_safety_doc)]

extern crate alloc;
#[macro_use]
extern crate macros;
extern crate platform;

// --- Core Modules ---
pub mod allocator;
pub mod c_rt;
pub mod callbacks;
pub mod debug;
pub mod dso;
pub mod header; // Assumes symlink or path to main relibc header module
pub mod linker;
pub mod reloc;
pub mod start;
pub mod tcb;
pub mod tls;
pub mod verify;

// --- Linux Parity Modules ---
pub mod gnu_hash;
pub mod linux_parity;
pub mod versioning;

use crate::{dso::DSO, linker::Linker};
use core::arch::global_asm;

// Global allocator using the custom allocator
use core::alloc::{GlobalAlloc, Layout};

struct RelibcAllocator;
unsafe impl GlobalAlloc for RelibcAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        allocator::alloc(layout.size(), layout.align())
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        // No deallocation in this simple allocator
    }
}

#[global_allocator]
static GLOBAL: RelibcAllocator = RelibcAllocator;

// Panic handler (uncommented)
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::intrinsics::abort()
}

// Define the entry point _start.
#[cfg(target_arch = "x86_64")]
global_asm!(
    ".globl _start",
    "_start:",
    "mov rdi, rsp", // Arg 1: Stack Pointer
    "call linker_entry",
    "ud2"
);

#[cfg(target_arch = "aarch64")]
global_asm!(
<<<<<<< HEAD
    ".globl _start",
    "_start:",
    "mov x0, sp",
    "bl linker_entry",
    "brk #1"
=======
    "
.weak _DYNAMIC
.hidden _DYNAMIC

.global _start
_start:
    mov x28, sp
    // align stack to 16 bytes
    and sp, x28, #0xfffffffffffffff0
    adr x1, _start
    mov x0, x28
    adrp x2, _DYNAMIC
    add x2, x2, #:lo12:_DYNAMIC
    // ld_so_start(stack=x0, ld_entry=x1, dynamic=x2)
    bl relibc_ld_so_start
    // restore original stack, clear registers, and jump to the new start function
    mov sp, x28
    mov x1, xzr
    mov x2, xzr
    mov x3, xzr
    mov x4, xzr
    mov x5, xzr
    mov x6, xzr
    mov x7, xzr
    mov x8, xzr
    mov x9, xzr
    mov x10, xzr
    mov x11, xzr
    mov x12, xzr
    mov x13, xzr
    mov x14, xzr
    mov x15, xzr
    mov x16, xzr
    mov x17, xzr
    mov x18, xzr
    mov x19, xzr
    mov x20, xzr
    mov x21, xzr
    mov x22, xzr
    mov x23, xzr
    mov x24, xzr
    mov x25, xzr
    mov x26, xzr
    mov x27, xzr
    mov x28, xzr
    mov x29, xzr
    mov x30, xzr
    br x0
    udf #0
"
);

#[cfg(target_arch = "x86")]
global_asm!(
    "
.globl _start
_start:
    push esp
    call relibc_ld_so_start
    pop esp

    # Restore original stack, clear registers, and jump to new start function
    xor ecx, ecx
    xor edx, edx
    xor ebx, ebx
    xor ebp, ebp
    xor esi, esi
    xor edi, edi
    fninit
    jmp eax
    ud2
"
);

#[cfg(target_arch = "x86_64")]
global_asm!(
    "
.weak _DYNAMIC
.hidden _DYNAMIC

.globl _start
_start:
    lea rsi, [rip + _start]

    # Save original stack and align stack to 16 bytes
    mov rbp, rsp
    and rsp, 0xfffffffffffffff0

    # Call ld_so_start(stack=rdi, ld_entry=rsi, dynamic=rdx)
    mov rdi, rbp
    lea rdx, [rip + _DYNAMIC]
    call relibc_ld_so_start

    # Restore original stack, clear registers, and jump to new start function
    mov rsp, rbp
    xor rcx, rcx
    xor rdx, rdx
    xor rdi, rdi
    xor rsi, rsi
    xor r8, r8
    xor r9, r9
    xor r10, r10
    xor r11, r11
    fninit
    jmp rax
    ud2
"
>>>>>>> upstream/master
);

#[cfg(target_arch = "riscv64")]
global_asm!(
<<<<<<< HEAD
    ".globl _start",
    "_start:",
    "mv a0, sp",
    "call linker_entry",
    "unimp"
=======
    "
.weak _DYNAMIC
.hidden _DYNAMIC

.globl _start
_start:
    # Save original stack and align stack to 16 bytes
    mv s0, sp
    andi sp, sp, -16

    # Call ld_so_start(stack=a0, ld_entry=a1, dynamic=a2)
    mv a0, s0
    lla a1, _start
    lla a2, _DYNAMIC
    call relibc_ld_so_start

    # Restore original stack, clear registers, and jump to new start function
    mv sp, s0
    mv t0, a0
    li ra, 0
    li t1, 0
    li t2, 0
    li s0, 0
    li s1, 0
    li a0, 0
    li a1, 0
    li a2, 0
    li a3, 0
    li a4, 0
    li a5, 0
    li a6, 0
    li a7, 0
    li s2, 0
    li s3, 0
    li s4, 0
    li s5, 0
    li s6, 0
    li s7, 0
    li s8, 0
    li s9, 0
    li s10, 0
    li s11, 0
    li t3, 0
    li t4, 0
    li t5, 0
    li t6, 0
    jr t0
    unimp
"
>>>>>>> upstream/master
);

/// The Rust Entry Point.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn linker_entry(sp: *const usize) -> ! {
    let main_dso = unsafe { DSO::new_executable(sp) };
    let load_base = main_dso.base_addr;

    if let Err(e) = unsafe { verify::verify_self_integrity(load_base) } {
        println!("{}", e);
        core::intrinsics::abort();
    }
    if let Err(e) = unsafe { verify::verify_bss_relocations() } {
        println!("{}", e);
        core::intrinsics::abort();
    }

    // Find envp to parse Tunables
    // Stack Layout: [Argc] [Argv...] [0] [Envp...]
    let argc = unsafe { *sp };
    let argv = unsafe { sp.add(1) };
    let envp = unsafe { argv.add(argc + 1) as *const *const i8 };

    // 3. Initialize Linker with Env vars
    let mut linker = Linker::new(envp);

    linker.link(main_dso);

    unsafe { enter_entry_point(sp, linker.get_entry_point()) };
}

#[cfg(target_arch = "x86_64")]
unsafe fn enter_entry_point(sp: *const usize, entry: usize) -> ! {
    unsafe {
        core::arch::asm!(
            "mov rsp, {0}",
            "jmp {1}",
            in(reg) sp,
            in(reg) entry,
            options(noreturn)
        )
    }
}

#[cfg(target_arch = "aarch64")]
unsafe fn enter_entry_point(sp: *const usize, entry: usize) -> ! {
    unsafe {
        core::arch::asm!(
            "mov sp, {0}",
            "br {1}",
            in(reg) sp,
            in(reg) entry,
            options(noreturn)
        )
    }
}

#[cfg(target_arch = "riscv64")]
unsafe fn enter_entry_point(sp: *const usize, entry: usize) -> ! {
    unsafe {
        core::arch::asm!(
            "mv sp, {0}",
            "jr {1}",
            in(reg) sp,
            in(reg) entry,
            options(noreturn)
        )
    }
}

/*
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::intrinsics::abort()
}
*/

#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dso_handle() {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn __rust_alloc(size: usize, align: usize) -> *mut u8 {
    unsafe { allocator::alloc(size, align) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn __rust_dealloc(_ptr: *mut u8, _size: usize, _align: usize) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn __rust_realloc(
    _ptr: *mut u8,
    _old_size: usize,
    align: usize,
    new_size: usize,
) -> *mut u8 {
    unsafe { allocator::alloc(new_size, align) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn __rust_alloc_zeroed(size: usize, align: usize) -> *mut u8 {
    unsafe { allocator::alloc_zeroed(size, align) }
}
