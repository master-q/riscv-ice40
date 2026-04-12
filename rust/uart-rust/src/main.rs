#![no_std]
#![no_main]

use core::arch::naked_asm;
use core::ptr::{read_volatile, write_volatile};
use core::fmt::Write;

#[unsafe(naked)]
#[no_mangle]
#[link_section = ".boot"]
unsafe extern "C" fn _start() -> ! {
    naked_asm!(
        "lui sp, 0x10",
        "j {main}",
        main = sym main_rust,
    )
}

struct Uart {
    base: usize,
}

impl Uart {
    const fn new(base: usize) -> Self { Self { base } }

    fn status(&self) -> u32 {
        unsafe { read_volatile((self.base + 4) as *const u32) }
    }
    fn send(&self, c: u8) {
        const UART_TX_EMPTY_BIT: u32 = 1 << 1;
        while self.status() & UART_TX_EMPTY_BIT == 0 {}
        unsafe { write_volatile(self.base as *mut u32, c as u32) }
    }
}

impl core::fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() { self.send(b); }
        Ok(())
    }
}

#[no_mangle]
fn main_rust() -> ! {
    const UART0_BASE: usize = 0x10010;
    let mut uart = Uart::new(UART0_BASE);

    let _ = write!(uart, "Hello {}\r\n", 2026);

    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
