# Embedded Development with the STM32F303VC Micro-controller

## Hardware Specification

CPU: ARM Cortex-M4 32-bit CPU with FPU (72 MHz max)
Voltage Range: 2.0v - 3.6v
Memory:
    - 128K to 256K Flash Memory
    - up to 40K SRAM
    - Hardware Parity check implemented on the first 16K

## Fundamentals for Understanding Embedded System Programming

We can begin to think about how to internalize this by breaking it down into a handful of stages.

### Stage 1: The compiler: Rust -> Thumb2 machine code

Target Triple: thumbv7em-none-eabihf (the ARM Thumb-2 instruction set with hardware floating point)
Breakdown:
    - thumbv7em (short for Thumb-2 for ARMv7-M)
    - none (no OS)
    - eabihf (embedded ABI, hard float)

The target is specified under the [build] section located in `.cargo/config.toml` which is located in the root directory of the specific project.

```
[build]
target = "thumbv7em-none-eabihf"
```

### Stage 2: The Linker: Places sections in the right memory addresses

The compiler produces an `ELF` file, but at this point, **it doesn't yet know *where* in memory to place things.**
This is where the `linker` comes in, guided by the `memory.x` file located in the root directory of the specific project.
In summary, The compiler produces the `ELF` file, and the Linker refers to the `memory.x` file to place things where they should be. More on the `memory.x` file later.

```
| ELF section   | Contains                                    | Lives in                      |
|---------------|---------------------------------------------|-------------------------------|
| .text         | Your compiled functions, interrupt handlers | Flash                         |
| .rodata       | `const` values, string literals             | Flash                         |
| .data         | `static mut` variables with initial values  | Flash (copied to RAM at boot) |
| .bss          | `static` variables initialised to zero      | RAM only (zeroed at boot)     |
| .stack        | The call stack                              | RAM                           |
```

**It's worth noting a critical detail: `.data` is stored in Flash, but must be in RAM at runtime. 
**This is due to the fact that `Flash` is `read-only` after programming.
**During `startup`, the code is `copied` into RAM.


### Stage 3: usage of the cortex-m-rt crate: "The invisible startup layer

This crate provides **two** things you'd otherwise need to write yourself.

1. the vector table: the first thing at address `0x0800_000` in Flash is not actually our `main()` -- it's actually a table function called a `vector table`.

2. the reset handler itself: before `main()` runs, this handler is responsible for doing the following:
    2a. COPY `.data` section from FLASH -> RAM
    2b. Zero out the `.bss` section in RAM
    2c. call main()

**This all happens invisibly because `cortext-m-rt` generates it when we apply the #[entry] attribute to our main function.


### Stage 4: The physical link: SWD(Serial Wire Debug)

This is where the hardware "side" of things start.

SWD(Serial Wire Debug): A two-wire protocol developed by ARM specifically for debugging and programming Cortex-M chips.
You only need two `signal lines` -- `SWDIO` (data) and `SWDCLK` (clock) - plus **ground.

The STM32F303VC has a second `ST32` chip **pre-loaded** with the `ST-LINK` firmware.

It acts as a **USB-to-SWD bridge**: your PC sees a USB device, and the ST-LINK translates that into SWD transactions to the target chip.

SWD gives the debugger **complete** access to the chip (this is what will allow us to read/write and flash the device).


### Stage 5: probe-rs: A modern flashing tool

"Speaks" to the ST-LINK over USB and knows the flash **layout** of hundreds of chips.

```
cargo flash --chip STM32F303VCTx --release
```

Under the hood it does the following: 
```
connect via USB → 
    identify the ST-LINK → 
        connect to target via SWD → 
            halt the CPU → 
            unlock Flash → 
            erase affected pages → 
            write your binary in 2 KB page chunks → 
            verify → 
            reset and run.
```



## What happens at power-on

Once flashed, the sequence every time the chip powers up or resets is completely deterministic:
```
Power on
  → CPU reads 0x0800_0000 → loads initial stack pointer into SP register
  → CPU reads 0x0800_0004 → gets Reset Handler address, jumps to it
  → Reset Handler copies .data from Flash to RAM
  → Reset Handler zeros .bss in RAM  
  → Reset Handler calls your main()
  → Your code runs
```


## Protocols

There are four distinct layers of protocols at play:
```
    1. the physical debug wire (simple USB): your local system talks to the ST-LINK chip over standard USB.

    2. SWD and JTAG, ARM DAP -- debug probe to target chip: These protocols cross the boundary from the 
    ST-LINK chip **to** the STM32 target.

    ARM DAP(Debug Access Port): On level above, this is what lets the `debugger` READ a memory address OR WRITE to a register.

    3. AHB and APB (on-chip internal buses): the `on-chip` peripheral buses: Hardware stuff happens -- more on this later.

    4. Peripheral protocols (chip to the outside world)
        - UART (Universal Asynchronous Receiver-Transmitter): Tx/Rx
        - SPI (Serial Peripheral Interface):
        - I2C (Inter-Integrated Circuit):
        - CAN bus

```

## MISC

```
cargo run -- -q -ex 'target remote :3333' -ex 'load' -ex 'set print asm-demangle on' -ex 'set style sources off' -ex 'b main' -ex 'c' target/thumbv7em-none-eabihf/debug/led-roulette
```
