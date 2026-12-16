// Licensed under the Apache-2.0 license

#![cfg_attr(target_arch = "riscv32", no_std)]
// allow empty loops on fatal errors
#![allow(clippy::empty_loop)]

#[cfg(feature = "fpga")]
mod fpga {
    const FPGA_UART_OUTPUT: *mut u32 = 0xa401_1014 as *mut u32;

    pub fn print(s: &str) {
        for b in s.bytes() {
            unsafe {
                core::ptr::write_volatile(FPGA_UART_OUTPUT, b as u32 | 0x100);
            }
        }
    }

    pub fn println(s: &str) {
        print(s);
        print("\n");
    }

    pub fn exit(code: u32) -> ! {
        unsafe {
            let b = if code == 0 { 0xff } else { 0x01 };
            core::ptr::write_volatile(FPGA_UART_OUTPUT, b as u32 | 0x100);
        }
        loop {}
    }
}

#[cfg(not(feature = "fpga"))]
mod emulator {
    const UART0: *mut u8 = 0x1000_1041 as *mut u8;
    const EMU_CTRL_EXIT: *mut u32 = 0x1000_2000 as *mut u32;

    pub fn print(s: &str) {
        for b in s.bytes() {
            unsafe {
                core::ptr::write_volatile(UART0, b);
            }
        }
    }

    pub fn println(s: &str) {
        print(s);
        print("\n");
    }

    pub fn exit(code: u32) -> ! {
        unsafe {
            core::ptr::write_volatile(EMU_CTRL_EXIT, code);
        }
        loop {}
    }
}

#[cfg(feature = "fpga")]
use caliptra_mcu_config_fpga::FPGA_MEMORY_MAP as MEMORY_MAP;
#[cfg(feature = "fpga")]
pub use fpga::{exit, print, println};

#[cfg(not(feature = "fpga"))]
use caliptra_mcu_config_emulator::EMULATOR_MEMORY_MAP as MEMORY_MAP;
#[cfg(not(feature = "fpga"))]
pub use emulator::{exit, print, println};

pub const OTP_OFFSET: u32 = MEMORY_MAP.otp_offset;
pub const LC_OFFSET: u32 = MEMORY_MAP.lc_offset;
pub const MCI_OFFSET: u32 = MEMORY_MAP.mci_offset;
