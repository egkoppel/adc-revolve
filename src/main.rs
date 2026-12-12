#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use esp_hal::main;
use esp_hal::time::Duration;
use esp_hal::timer::timg::{MwdtStage, MwdtStageAction, TimerGroup, Wdt};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // todo: log error somewhere
    esp_hal::system::software_reset()
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default();
    let peripherals = esp_hal::init(config);

    let mut wdt = {
        let mut wdt = TimerGroup::new(peripherals.TIMG0).wdt;
        wdt.set_timeout(MwdtStage::Stage0, Duration::from_millis(100));
        wdt.set_stage_action(MwdtStage::Stage0, MwdtStageAction::ResetSystem);
        wdt.enable();
        wdt.feed();
        wdt
    };

    loop {
        wdt.feed();
    }
}
