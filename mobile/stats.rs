//! Compile with the command in the release notes. Inputs are the last 200 requests.
#![no_std]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[no_mangle]
pub extern "C" fn success_percent(requests: u32, errors: u32) -> u32 {
    if requests == 0 || requests > 200 || errors > requests {
        return 0;
    }
    ((requests - errors) * 100 + requests / 2) / requests
}
