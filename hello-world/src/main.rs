#![deny(unsafe_code)]
#![no_main]
#![no_std]

#[allow(unused_imports)]
use aux6::{entry, iprint, iprintln};

#[entry]
fn main() -> ! {
    //let mut itm = aux6::init(); // ITM = Instrumentation Trace MacroCell -- a communication
    // protocol on top of SWD (Serial Wire Debug) which can send
    // messages from the microcontroller to the debugging host.

    //iprintln!(&mut itm.stim[0], "Hello, world!");

    //loop {}

    panic!("Hello, world@!");
}
