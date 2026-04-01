#![no_main]
#![no_std]

//use core::ptr;

#[allow(unused_imports)]
use aux7::{entry, iprint, iprintln};

#[entry]
fn main() -> ! {
    aux7::init();
    /*
    unsafe {
        const GPIO_BSRR: u32 = 0x48001018; // REGISTER_OFFSET 0x4800_0x18

        // on
        ptr::write_volatile(GPIO_BSRR as *mut u32, 1 << 9);
        ptr::write_volatile(GPIO_BSRR as *mut u32, 1 << 11);
        // off
        ptr::write_volatile(GPIO_BSRR as *mut u32, 1 << (9 + 16));
        ptr::write_volatile(GPIO_BSRR as *mut u32, 1 << (11 + 16));
    }
    */

    unsafe {
        // Section 3.2.2 Memory map and register boundary addresses (Reference Manual)
        const GPIO_BSRR: u32 = 0x48001018; // REGISTER_OFFSET 0x4800_0x18

        // Section 6.4 LEDs (User Manual)
        // LD3 -> PE9 (North, Red LED)
        // LD7 -> PE11 (East, Green LED)
        // LD10 -> PE13 (South, Red LED)
        // LD6 -> PE15 (West, Green LED)

        // BSRR (Bit Set Reset Register)
        // Section 11.4.7 GPIO port bit set/reset register (GPIOx_BSRR) (Reference Manual)

        // **Note: these are a total of 8 WRITES
        // when compiled with `--release`, the Rust compiler MERGES writes and this will produce a
        // SINGLE WRITE instead. In other words, we need to prevent LLVM from `misoptimizing` our
        // program -- which is where `volatile` operations come in.

        // set HIGH
        // this should turn N, E, S, W LEDs to ON.
        *(GPIO_BSRR as *mut u32) = 1 << 9; // set BS9 to HIGH
        *(GPIO_BSRR as *mut u32) = 1 << 11; // set BS11 to HIGH
        *(GPIO_BSRR as *mut u32) = 1 << 13; // set BS13 to HIGH
        *(GPIO_BSRR as *mut u32) = 1 << 15; // set BS15 to HIGH

        // set LOW
        // this should turn N, E, S, W LEDs to OFF.
        *(GPIO_BSRR as *mut u32) = 1 << (9 + 16); // set BR9 to LOW
        *(GPIO_BSRR as *mut u32) = 1 << (11 + 16); // set BR11 to LOW
        *(GPIO_BSRR as *mut u32) = 1 << (13 + 16); // set BR13 to LOW
        *(GPIO_BSRR as *mut u32) = 1 << (15 + 16); // set BR15 to LOW
    }

    loop {}
}
