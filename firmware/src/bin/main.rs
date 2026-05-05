#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

esp_bootloader_esp_idf::esp_app_desc!();

use esp_hal::{
    clock::CpuClock,
    gpio::{Level, Output, OutputConfig},
    main,
    time::{Duration, Instant},
    usb_serial_jtag::UsbSerialJtag,
};

#[derive(Clone, Copy)]
enum State {
    Available, // green
    Idle,      // yellow-
    Busy,      // red
    InMeeting, // blinking red
}

#[derive(Clone, Copy)]
enum Color {
    Red = 0b100,
    Green = 0b010,
    Blue = 0b001,
    Yellow = 0b110,
    _Cyan = 0b011,
    Magenta = 0b101,
    White = 0b111,
    _Off = 0b000,
}

// looool never do this
impl core::ops::BitAnd for Color {
    type Output = bool;
    fn bitand(self, rhs: Self) -> bool {
        (self as u8) & (rhs as u8) != 0
    }
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let usb = UsbSerialJtag::new(peripherals.USB_DEVICE);
    let (mut rx, _tx) = usb.split();

    // common anode -> low = on
    let mut red = Output::new(peripherals.GPIO0, Level::High, OutputConfig::default());
    let mut green = Output::new(peripherals.GPIO1, Level::High, OutputConfig::default());
    let mut blue = Output::new(peripherals.GPIO2, Level::High, OutputConfig::default());

    let mut state = Option::<State>::None;

    // for blinking
    let mut last_blink = Instant::now();
    let mut plinking = false;

    macro_rules! set_color {
        ($color:expr) => {{
            red.set_level(if $color & Color::Red {
                Level::Low
            } else {
                Level::High
            });
            green.set_level(if $color & Color::Green {
                Level::Low
            } else {
                Level::High
            });
            blue.set_level(if $color & Color::Blue {
                Level::Low
            } else {
                Level::High
            });
        }};
    }

    loop {
        // listen for state from uart
        // state = Some(State::Available);
        while let Ok(b) = rx.read_byte() {
            state = match b {
                b'A' => Some(State::Available),
                b'I' => Some(State::Idle),
                b'B' => Some(State::Busy),
                b'M' => Some(State::InMeeting),
                b'O' => None,
                _ => state,
            };
        }

        match state {
            Some(State::Available) => set_color!(Color::Green),
            Some(State::Idle) => set_color!(Color::Yellow),
            Some(State::Busy) => set_color!(Color::Red),
            Some(State::InMeeting) => {
                if plink(&mut last_blink) {
                    plinking = !plinking;
                }
                set_color!(if plinking { Color::Red } else { Color::White });
            }
            None => set_color!(Color::Magenta),
        }
    }
}

fn plink(last_blink: &mut Instant) -> bool {
    let now = Instant::now();
    if now - *last_blink > Duration::from_millis(1000) {
        *last_blink = now;
        true
    } else {
        false
    }
}
