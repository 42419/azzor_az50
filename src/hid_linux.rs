//! Stub HID backend for the headless Linux preview build.
//!
//! The shipping target is Windows; this backend reports no devices so the
//! UI can be rendered and the protocol self-test can run on a workstation.

#![allow(dead_code)]

pub const REPORT_LEN: usize = 33;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Transport {
    Feature,
    Interrupt,
}

pub struct DeviceRef {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
}

pub struct Device {
    pub transport: Transport,
}

#[derive(Default, Clone)]
pub struct Info {
    pub identify: [u8; 4],
    pub fw: u16,
    pub power: u8,
    pub charging: u8,
    pub online: bool,
}

impl Device {
    pub fn enumerate() -> Vec<DeviceRef> {
        Vec::new()
    }

    pub fn open(_path: &str) -> Option<Device> {
        None
    }

    pub fn close(&mut self) {}

    pub fn transact(&mut self, _cmd: u8, _sub: u8, _param: u8, _payload: &[u8]) -> Result<Vec<u8>, u32> {
        Err(0)
    }

    pub fn handshake(&mut self, _identify: [u8; 4]) -> Option<Info> {
        None
    }

    pub fn sync_info(&mut self) -> Option<Info> {
        None
    }
}
