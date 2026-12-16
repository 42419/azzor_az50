//! Stub HID backend for the headless Linux preview build.
//!
//! The shipping target is Windows; this backend reports no devices so the
//! UI can be rendered and the protocol self-test can run on a workstation.

#![allow(dead_code)]

pub const REPORT_LEN: usize = 33;
pub const DETAIL_CBSIZE: u32 = if cfg!(target_pointer_width = "64") {
    8
} else {
    6
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Transport {
    Feature,
    Interrupt,
}

#[derive(Clone, Debug)]
pub struct DeviceRef {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub input_len: u16,
    pub output_len: u16,
    pub feature_len: u16,
}

impl DeviceRef {
    pub fn interface_rank(&self) -> (u8, u8) {
        let vendor = if self.usage_page >= 0xFF00 { 0 } else { 1 };
        let long_feature = self.feature_len as usize >= REPORT_LEN;
        let long_io =
            self.input_len as usize >= REPORT_LEN || self.output_len as usize >= REPORT_LEN;
        let reports = if long_feature {
            0
        } else if long_io {
            1
        } else {
            2
        };
        (vendor, reports)
    }

    pub fn describe(&self) -> String {
        format!(
            "id={:04X}_{:04X} usagePage=0x{:04X} usage=0x{:02X} F={} I={} O={}",
            self.vid,
            self.pid,
            self.usage_page,
            self.usage,
            self.feature_len,
            self.input_len,
            self.output_len
        )
    }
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

    pub fn transact(
        &mut self,
        _cmd: u8,
        _sub: u8,
        _param: u8,
        _payload: &[u8],
    ) -> Result<Vec<u8>, u32> {
        Err(0)
    }

    pub fn handshake(&mut self, _identify: [u8; 4]) -> Option<Info> {
        None
    }

    pub fn sync_info(&mut self) -> Option<Info> {
        None
    }
}
