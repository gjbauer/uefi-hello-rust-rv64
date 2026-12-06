#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::time::Duration;

use uefi::prelude::*;
use uefi_raw::table::system::SystemTable;

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.efi_main")]
pub extern "C" fn efi_main(
    image_handle: Handle,
    system_table: *const SystemTable,
) -> Status {
    unsafe {
        uefi::boot::set_image_handle(image_handle);
        uefi::table::set_system_table(system_table);
    }

    uefi::system::with_stdout(|stdout| {
        stdout.output_string(
            uefi::cstr16!("Hello from RV64 UEFI!\r\n")
        ).unwrap();
    });

    boot::stall(Duration::from_secs(10));

    Status::SUCCESS
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
