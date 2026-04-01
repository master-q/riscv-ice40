#![no_std]
#![no_main]

use core::arch::naked_asm;
use core::ptr::{read_volatile, write_volatile};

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

const UART0_BASE: usize = 0x10010;
const UART_DATA:   *mut u32   = (UART0_BASE + 0) as *mut u32;
const UART_STATUS: *const u32 = (UART0_BASE + 4) as *const u32;

const UART_TX_EMPTY_BIT: u32 = 1 << 1;

fn uart_tx_empty() -> bool {
    unsafe { read_volatile(UART_STATUS) & UART_TX_EMPTY_BIT != 0 }
}

fn uart_send(c: u8) {
    while !uart_tx_empty() {}
    unsafe { write_volatile(UART_DATA, c as u32) }
}

#[no_mangle]
fn main_rust() -> ! {
    for _ in 0..10 {
        uart_send(b'a');
    }
    loop {}
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
