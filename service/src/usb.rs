use crate::State;
use anyhow::{Result, anyhow};
use serialport::{SerialPort, SerialPortType};
use std::time::Duration;

// esp32c3 tags
const ESP_VID: u16 = 0x303A;
const ESP_PID_USB_JTAG: u16 = 0x1001;

pub fn find_and_open() -> Result<Box<dyn SerialPort>> {
    let port_name = serialport::available_ports()?
        .iter()
        .find_map(|port| match &port.port_type {
            SerialPortType::UsbPort(info)
                if info.vid == ESP_VID && info.pid == ESP_PID_USB_JTAG =>
            {
                Some(port.port_name.clone())
            }
            _ => None,
        })
        .ok_or_else(|| anyhow!("no microcontroller :("))?;

    let port = serialport::new(&port_name, 115_200)
        .timeout(Duration::from_secs(2))
        .open()?;

    Ok(port)
}

pub fn send(port: &mut Box<dyn SerialPort>, state: State) -> Result<()> {
    port.write_all(&[state.as_byte()])?;
    Ok(())
}
