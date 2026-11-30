//! Minimal bare-metal runtime for the Baochip-1x (machine mode, no HAL).
//!
//! Register layout and memory map follow `xous-core` (`utralib` bao1x, `baremetal/src/platform/bao1x`).

use core::fmt::{self, Write};
use core::ptr::{read_volatile, write_volatile};

core::arch::global_asm!(
    r#"
    .section .text.init, "ax"
    .global _start
_start:
    .option push
    .option norelax
    la      gp, __global_pointer$
    .option pop
    la      sp, _stack_top

    la      t0, _trap
    csrw    mtvec, t0

    la      t0, _sbss
    la      t1, _ebss
1:  bgeu    t0, t1, 2f
    sw      zero, 0(t0)
    addi    t0, t0, 4
    j       1b
2:
    la      t0, _sidata
    la      t1, _sdata
    la      t2, _edata
3:  bgeu    t1, t2, 4f
    lw      t3, 0(t0)
    sw      t3, 0(t1)
    addi    t0, t0, 4
    addi    t1, t1, 4
    j       3b
4:
    call    rust_main

    .balign 4
_trap:
    call    trap_handler
"#
);

const DUART_BASE: usize = 0x4004_2000;
const DUART_TXD: *mut u32 = DUART_BASE as *mut u32;
const DUART_CR: *mut u32 = (DUART_BASE + 0x4) as *mut u32;
const DUART_SR: *const u32 = (DUART_BASE + 0x8) as *const u32;

/// The on-chip debug UART.
pub struct Duart;

impl Duart {
    fn putc(&self, c: u8) {
        unsafe {
            if read_volatile(DUART_CR) & 1 == 0 {
                write_volatile(DUART_CR, 1);
            }
            while read_volatile(DUART_SR) & 1 != 0 {}
            write_volatile(DUART_TXD, c as u32);
        }
    }
}

impl Write for Duart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().for_each(|c| self.putc(c));
        Ok(())
    }
}

#[unsafe(no_mangle)]
extern "C" fn trap_handler() -> ! {
    let mcause: usize;
    let mepc: usize;
    unsafe {
        core::arch::asm!("csrr {0}, mcause", "csrr {1}, mepc", out(reg) mcause, out(reg) mepc);
    }
    let _ = write!(Duart, "\r\ntrap: mcause={mcause:#x} mepc={mepc:#x}\r\n");
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let _ = write!(Duart, "\r\npanic: {info}\r\n");
    loop {
        core::hint::spin_loop();
    }
}
