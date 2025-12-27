#![no_std]
#![no_main]

use core::fmt::Write;
use uefi::prelude::*;

#[entry]
fn efi_main() -> Status {
    // 初始化 uefi helpers（日志等），可选

    // 等一会儿（或直接返回），这里直接返回成功
    Status::SUCCESS
}
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
