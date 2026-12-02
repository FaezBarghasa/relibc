#![no_std]
#![allow(internal_features)]
<<<<<<< HEAD
#![feature(
    asm_const,
    core_intrinsics,
    int_roundings,
    slice_ptr_get,
    sync_unsafe_cell,
    x86_amx_intrinsics
)]
#![forbid(unreachable_patterns)]

use core::{
    cell::UnsafeCell,
    mem::{size_of, MaybeUninit},
    ptr,
};

use c_rt::ExpectTlsFree;
use generic_rt::GenericTcb;
=======
#![deny(unsafe_op_in_unsafe_fn)]
#![feature(core_intrinsics, int_roundings, slice_ptr_get, sync_unsafe_cell)]
#![forbid(unreachable_patterns)]

use core::cell::UnsafeCell;

use generic_rt::GenericTcb;
use redox_protocols::protocol::ProcMeta;
>>>>>>> upstream/master
use syscall::Sigcontrol;

use self::{
    proc::{FdGuard, FdGuardUpper, STATIC_PROC_INFO},
<<<<<<< HEAD
    protocol::ProcMeta,
    start::Stack,
=======
>>>>>>> upstream/master
    sync::Mutex,
    sys::FdTbl,
};

extern crate alloc;

#[macro_export]
macro_rules! asmfunction(
    ($name:ident $(($($arg:ty),*))? $(-> $ret:ty)? : [$($asmstmt:expr),*$(,)?] <= [$($decl:ident = $(sym $symname:ident)?$(const $constval:expr)?),*$(,)?]$(,)? ) => {
        ::core::arch::global_asm!(concat!("
            .p2align 4
            .section .text.", stringify!($name), ", \"ax\", @progbits
            .globl ", stringify!($name), "
            .type ", stringify!($name), ", @function
        ", stringify!($name), ":
        ", $($asmstmt, "\n",)* "
            .size ", stringify!($name), ", . - ", stringify!($name), "
        "), $($($decl = $(sym $symname)?$(const $constval)?),*)?);

        extern "C" {
            pub fn $name($($(_: $arg),*)?) $(-> $ret)?;
        }
    }
);

pub mod arch;
pub mod c_rt;
pub mod proc;

// TODO: Replace auxvs with a non-stack-based interface, but keep getauxval for compatibility
#[path = "../../src/platform/auxv_defs.rs"]
pub mod auxv_defs;

<<<<<<< HEAD
// Local Redox-specific auxv constants (unconditionally compiled)
mod auxv_constants;

pub mod protocol;
=======
>>>>>>> upstream/master
pub mod signal;
pub mod start;
pub mod sync;
pub mod sys;
pub mod thread;

#[derive(Debug, Default)]
pub struct RtTcb {
    pub control: Sigcontrol,
    pub arch: UnsafeCell<crate::arch::SigArea>,
    pub thr_fd: UnsafeCell<Option<FdGuardUpper>>,
}
impl RtTcb {
    pub fn current() -> &'static Self {
        unsafe {
            &generic_rt::GenericTcb::<Self, arch::TcbExtension>::current()
                .unwrap()
                .os_specific
        }
    }
    pub fn thread_fd(&self) -> &FdGuardUpper {
        unsafe { (&*self.thr_fd.get()).as_ref().unwrap() }
    }
}

pub type Tcb = GenericTcb<RtTcb, arch::TcbExtension>;

pub fn new_tcb(stack: Stack) -> Tcb {
    Tcb {
        tcb_ptr: ptr::null_mut(),
        tcb_len: 0,
        tls_end: ptr::null_mut(),
        dtv: ptr::null_mut(),
        dtv_len: 0,
        os_specific: Default::default(),
        platform_specific: arch::TcbExtension {
            self_ptr: ptr::null_mut(),
            stack_base: stack.base,
            stack_size: stack.len,
            tls_dtv: ptr::null_mut(),
            tls_dtv_len: 0,
            tls_static_base: ptr::null_mut(),
            my_thread_local: 0,
        },
    }
}

// TODO: Remove this by keeping the TCB initialized during exec
// and informing ld.so through some other way.
pub static TLS_ACTIVATED: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

/// OS and architecture specific code to activate TLS - Redox aarch64
#[allow(unsafe_op_in_unsafe_fn)]
#[cfg(target_arch = "aarch64")]
pub unsafe fn tcb_activate(tcb: &Tcb) {
    core::arch::asm!(
        "msr tpidr_el0, {}",
        in(reg) tcb,
    );
    TLS_ACTIVATED.store(true, core::sync::atomic::Ordering::Relaxed);
}

/// OS and architecture specific code to activate TLS - Redox x86
#[allow(unsafe_op_in_unsafe_fn)]
#[cfg(target_arch = "x86")]
pub unsafe fn tcb_activate(tcb: &Tcb) {
    let mut env = syscall::EnvRegisters::default();

<<<<<<< HEAD
    let file = tcb
        .os_specific
        .thread_fd()
        .dup(b"regs/env")
        .expect_notls("failed to open handle for process registers");
=======
    let file_fd = crate::sys::dup_into_upper_raw(tcb.thread_fd().as_raw_fd(), b"regs/env")
        .expect("failed to open handle for process registers");
>>>>>>> upstream/master

    syscall::read(file_fd, &mut env).expect("failed to read gsbase");

    env.gsbase = tcb.tls_end as u32;

    syscall::write(file_fd, &env).expect("failed to write gsbase");

    let _ = crate::sys::close_raw(file_fd);

    TLS_ACTIVATED.store(true, core::sync::atomic::Ordering::Relaxed);
}

/// OS and architecture specific code to activate TLS - Redox x86_64
#[allow(unsafe_op_in_unsafe_fn)]
#[cfg(target_arch = "x86_64")]
pub unsafe fn tcb_activate(tcb: &Tcb) {
    let mut env = syscall::EnvRegisters::default();

<<<<<<< HEAD
    let file = tcb
        .os_specific
        .thread_fd()
        .dup(b"regs/env")
        .expect_notls("failed to open handle for process registers");
=======
    let file_fd = crate::sys::dup_into_upper_raw(tcb.thread_fd().as_raw_fd(), b"regs/env")
        .expect("failed to open handle for process registers");
>>>>>>> upstream/master

    syscall::read(file_fd, &mut env).expect("failed to read fsbase");

    env.fsbase = tcb as *const Tcb as u64;

    syscall::write(file_fd, &env).expect("failed to write fsbase");

    let _ = crate::sys::close_raw(file_fd);

    TLS_ACTIVATED.store(true, core::sync::atomic::Ordering::Relaxed);
}

/// OS and architecture specific code to activate TLS - Redox riscv64
#[allow(unsafe_op_in_unsafe_fn)]
#[cfg(target_arch = "riscv64")]
pub unsafe fn tcb_activate(tcb: &Tcb) {
    core::arch::asm!(
        "mv tp, {}",
        in(reg) tcb,
    );
    TLS_ACTIVATED.store(true, core::sync::atomic::Ordering::Relaxed);
}

/// Initialize redox-rt in situations where relibc is not used
#[allow(unsafe_op_in_unsafe_fn)]
#[cfg(not(feature = "proc"))]
pub unsafe fn initialize_freestanding(this_thr_fd: FdGuardUpper) -> &'static FdGuardUpper {
    // TODO: This code is a hack! Integrate the ld_so TCB code into generic-rt, and then use that
    // (this function will need pointers to the ELF structs normally passed in auxvs), so the TCB
    // is initialized properly.

    // TODO: TLS
    let page = {
        &mut *(syscall::fmap(
            !0,
            &syscall::Map {
                offset: 0,
                size: syscall::PAGE_SIZE,
                flags: syscall::MapFlags::PROT_READ
                    | syscall::MapFlags::PROT_WRITE
                    | syscall::MapFlags::MAP_PRIVATE,
                address: 0,
            },
        )
        .unwrap() as *mut Tcb)
    };
    page.tcb_ptr = page;
    page.tcb_len = syscall::PAGE_SIZE;
    page.tls_end = (page as *mut Tcb).cast();

    let cur_filetable_fd = syscall::dup_into(
        this_thr_fd.as_raw_fd(),
        this_thr_fd.as_raw_fd() + 1,
        b"filetable-binary",
    )
    .expect("failed to open filetable-binary");

    current_filetable()
        .init_from_fd(FdGuard::new(cur_filetable_fd).to_upper().unwrap())
        .expect("failed to populate fds");

    // Make sure to use ptr::write to prevent dropping the existing FdGuard
    page.os_specific.thr_fd.get().write(Some(this_thr_fd));

    unsafe {
        tcb_activate(page);
    }
    TLS_ACTIVATED.store(true, core::sync::atomic::Ordering::Relaxed);

    initialize();

    (*page.os_specific.thr_fd.get()).as_ref().unwrap()
}
pub(crate) fn read_proc_meta(proc: &FdGuardUpper) -> syscall::Result<ProcMeta> {
    let mut bytes = [0_u8; size_of::<ProcMeta>()];
    proc.read(&mut bytes)?;
    Ok(*plain::from_bytes::<ProcMeta>(&bytes).unwrap())
}
pub unsafe fn initialize(
    #[cfg(feature = "proc")] proc_fd: FdGuardUpper,
    #[cfg(feature = "proc")] ns_fd: Option<FdGuardUpper>,
) {
    #[cfg(feature = "proc")]
    let metadata = read_proc_meta(&proc_fd).unwrap();

    #[cfg(not(feature = "proc"))]
    // Bootstrap mode, don't associate proc fds with PIDs
    let metadata = ProcMeta::default();

    #[cfg(feature = "proc")]
    {
        unsafe { crate::arch::PROC_FD.get().write(proc_fd.as_raw_fd()) };
    }

    unsafe {
        STATIC_PROC_INFO.get().write(StaticProcInfo {
            pid: metadata.pid,

            #[cfg(feature = "proc")]
            proc_fd: Some(proc_fd),

            #[cfg(not(feature = "proc"))]
            proc_fd: None,
        })
    };

    #[cfg(feature = "proc")]
    {
        *DYNAMIC_PROC_INFO.lock() = DynamicProcInfo {
            pgid: metadata.pgid,
            ruid: metadata.ruid,
            euid: metadata.euid,
            suid: metadata.suid,
            egid: metadata.egid,
            rgid: metadata.rgid,
            sgid: metadata.sgid,
            ns_fd,
        };
    }
}

pub(crate) struct StaticProcInfo {
    pid: u32,
    proc_fd: Option<FdGuardUpper>,
}
pub struct DynamicProcInfo {
    pub pgid: u32,
    pub euid: u32,
    pub suid: u32,
    pub ruid: u32,
    pub egid: u32,
    pub rgid: u32,
    pub sgid: u32,
    pub ns_fd: Option<FdGuardUpper>,
}

static DYNAMIC_PROC_INFO: Mutex<DynamicProcInfo> = Mutex::new(DynamicProcInfo {
    pgid: u32::MAX,
    ruid: u32::MAX,
    euid: u32::MAX,
    suid: u32::MAX,
    rgid: u32::MAX,
    egid: u32::MAX,
    sgid: u32::MAX,
    ns_fd: None,
});

#[inline]
pub(crate) fn static_proc_info() -> &'static StaticProcInfo {
    unsafe { &*STATIC_PROC_INFO.get() }
}
#[inline]
pub fn current_proc_fd() -> &'static FdGuardUpper {
    let info = static_proc_info();
    info.proc_fd.as_ref().unwrap()
}
#[inline]
pub fn current_namespace_fd() -> syscall::Result<usize> {
    DYNAMIC_PROC_INFO
        .lock()
        .ns_fd
        .as_ref()
        .map(|g| g.as_raw_fd())
        .ok_or(syscall::Error::new(syscall::ENOENT))
}
struct ChildHookCommonArgs {
    new_thr_fd: FdGuard,
    new_proc_fd: Option<FdGuard>,
    new_filetable_fd: FdGuardUpper,
}

unsafe fn child_hook_common(args: ChildHookCommonArgs) {
    let new_filetable_fd = args.new_filetable_fd;

    let old_filetable_fd;
    {
        let fdtbl = current_filetable();
        old_filetable_fd = fdtbl.take();
        fdtbl.set_fd(new_filetable_fd);
        let mut guard = fdtbl.inner.lock();
        guard
            .override_at(args.new_thr_fd.as_raw_fd(), None)
            .expect("failed to add new_thr_fd");
        if let Some(new_proc_fd) = args.new_proc_fd.as_ref() {
            guard
                .override_at(new_proc_fd.as_raw_fd(), None)
                .expect("failed to add new_proc_fd");
        }
        if let Some(ref old) = old_filetable_fd {
            let _ = guard.remove(old.as_raw_fd());
        }
    }

    let new_thr_fd = args.new_thr_fd.to_upper().unwrap();
    let new_proc_fd = args.new_proc_fd.map(|x| x.to_upper().unwrap());

    // TODO: just pass PID to child rather than obtaining it via IPC?
    #[cfg(feature = "proc")]
    let metadata = read_proc_meta(
        new_proc_fd
            .as_ref()
            .expect("must be present with proc feature"),
    )
    .unwrap();

    #[cfg(not(feature = "proc"))]
    let metadata = ProcMeta::default();

    if let Some(proc_fd) = &new_proc_fd {
        unsafe { crate::arch::PROC_FD.get().write(proc_fd.as_raw_fd()) };
    }

    let old_proc_fd = unsafe {
        STATIC_PROC_INFO
            .get()
            .replace(StaticProcInfo {
                pid: metadata.pid,
                proc_fd: new_proc_fd,
            })
            .proc_fd
    };
    drop(old_proc_fd);

    let old_thr_fd = unsafe { RtTcb::current().thr_fd.get().replace(Some(new_thr_fd)) };
    drop(old_thr_fd);

    drop(old_filetable_fd);
}

pub static FILETABLE: FdTbl = FdTbl::new();

#[inline]
pub fn current_filetable() -> &'static FdTbl {
    &FILETABLE
}
