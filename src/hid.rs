//! HID transport + AZ50 command protocol.
//!
//! Two transports are used by the stock tool depending on how the mouse is
//! attached (USB cable vs. 2.4G dongle):
//!   * Feature reports — 33-byte packets with report id `0x0F`.
//!   * Interrupt pipe   — 33-byte packets with a checksum in the last byte.
//!
//! `handshake` probes both and keeps whichever answers the identify command.

use crate::sys::*;
use core::ffi::c_void;
use core::ptr;

pub const REPORT_LEN: usize = 33;
pub const REPORT_ID: u8 = 0x0F;

const ERROR_IO_PENDING: u32 = 997;
const REPLY_DELAY_MS: u32 = 25;
const BUSY_RETRY_MS: u32 = 100;
const MAX_POLLS: usize = 3;
const IO_TIMEOUT_MS: u32 = 1000;
const READ_TIMEOUT_MS: u32 = 500;
/// Access mask used by the stock tool when opening an interface just to read
/// its HID metadata. Opening with `GENERIC_READ | GENERIC_WRITE` can fail on
/// keyboard/mouse collections that another driver has claimed.
const METADATA_ACCESS: u32 = 0x0012_019F;
/// `sizeof(SP_DEVICE_INTERFACE_DETAIL_DATA_W)`: 8 on 64-bit Windows, 6 on
/// 32-bit. Passing the 32-bit value on x64 makes every detail query fail.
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

/// One HID interface found during enumeration, with the caps the stock tool
/// logs (`id=vid_pid, ug=usagePage_usage, F/I/O lengths`).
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
    /// Vendor-defined HID collections are where the AZ50 exposes its 33-byte
    /// command reports; standard mouse/keyboard collections share the same
    /// VID/PID on the composite device and must be tried last.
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

    /// Short diagnostic description used in the communication log.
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
    pub handle: HANDLE,
    pub transport: Transport,
    seq: u8,
    ev: HANDLE,
}

/// Device status parsed from the identify reply.
#[derive(Default, Clone)]
pub struct Info {
    pub identify: [u8; 4],
    pub fw: u16,
    pub power: u8,
    /// Raw status byte from the identify reply (p[12] of the payload).
    pub charging: u8,
    /// True while the mouse reports itself online (payload byte 14).
    pub online: bool,
}

impl Device {
    /// Lists every present HID interface. No report-length filter is applied
    /// here: the stock tool enumerates and records all HID collections and
    /// leaves interface selection to the connection step.
    pub fn enumerate() -> Vec<DeviceRef> {
        unsafe {
            let mut guid = GUID {
                d1: 0,
                d2: 0,
                d3: 0,
                d4: [0; 8],
            };
            HidD_GetHidGuid(&mut guid);
            let set = SetupDiGetClassDevsW(
                &guid,
                ptr::null(),
                ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            );
            if set == INVALID_HANDLE_VALUE {
                return Vec::new();
            }
            let mut out = Vec::new();
            let mut idx = 0u32;
            loop {
                let mut did = SP_DEVICE_INTERFACE_DATA {
                    cbSize: core::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                    InterfaceClassGuid: guid,
                    Flags: 0,
                    Reserved: 0,
                };
                if SetupDiEnumDeviceInterfaces(set, ptr::null_mut(), &guid, idx, &mut did) == 0 {
                    break;
                }
                idx += 1;
                let mut need = 0u32;
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &mut did,
                    ptr::null_mut(),
                    0,
                    &mut need,
                    ptr::null_mut(),
                );
                if need == 0 || need > 4096 {
                    continue;
                }
                let mut buf = vec![0u8; need as usize];
                ptr::write_unaligned(buf.as_mut_ptr() as *mut u32, DETAIL_CBSIZE);
                if SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &mut did,
                    buf.as_mut_ptr() as *mut c_void,
                    need,
                    &mut need,
                    ptr::null_mut(),
                ) == 0
                {
                    continue;
                }
                // DevicePath follows the DWORD cbSize immediately on both
                // 32-bit and 64-bit Windows (offset 4); only the struct size
                // differs because of trailing alignment padding.
                let path_ptr = buf.as_ptr().add(4) as *const u16;
                let max_chars = buf.len().saturating_sub(4) / 2;
                let path = read_wide_bounded(path_ptr, max_chars);
                if path.is_empty() {
                    continue;
                }
                let mut h = CreateFileW(
                    path_ptr,
                    METADATA_ACCESS,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    ptr::null_mut(),
                    OPEN_EXISTING,
                    0,
                    ptr::null_mut(),
                );
                if h == INVALID_HANDLE_VALUE {
                    // Some collections deny read access; metadata queries
                    // also work on a zero-access handle.
                    h = CreateFileW(
                        path_ptr,
                        0,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        ptr::null_mut(),
                        OPEN_EXISTING,
                        0,
                        ptr::null_mut(),
                    );
                }
                if h == INVALID_HANDLE_VALUE {
                    continue;
                }
                let mut attrs = HIDD_ATTRIBUTES {
                    Size: core::mem::size_of::<HIDD_ATTRIBUTES>() as u32,
                    ..Default::default()
                };
                let mut caps = HIDP_CAPS::default();
                let mut pp: *mut c_void = ptr::null_mut();
                let ok = HidD_GetAttributes(h, &mut attrs) != 0;
                let ok2 = HidD_GetPreparsedData(h, &mut pp) != 0;
                let ok3 = ok2 && HidP_GetCaps(pp, &mut caps) != 0;
                if ok2 {
                    HidD_FreePreparsedData(pp);
                }
                CloseHandle(h);
                if ok && ok3 {
                    out.push(DeviceRef {
                        path,
                        vid: attrs.VendorID,
                        pid: attrs.ProductID,
                        usage_page: caps.UsagePage,
                        usage: caps.Usage,
                        input_len: caps.InputReportByteLength,
                        output_len: caps.OutputReportByteLength,
                        feature_len: caps.FeatureReportByteLength,
                    });
                }
            }
            SetupDiDestroyDeviceInfoList(set);
            out
        }
    }

    pub fn open(path: &str) -> Option<Device> {
        unsafe {
            let h = CreateFileW(
                wide(path).as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null_mut(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                ptr::null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                return None;
            }
            let ev = CreateEventW(ptr::null_mut(), 1, 0, ptr::null());
            Some(Device {
                handle: h,
                transport: Transport::Feature,
                seq: 0,
                ev,
            })
        }
    }

    pub fn close(&mut self) {
        unsafe {
            if self.handle != INVALID_HANDLE_VALUE && !self.handle.is_null() {
                CloseHandle(self.handle);
            }
        }
        self.handle = ptr::null_mut();
    }

    /// Sends one command and returns the reply payload on success.
    pub fn transact(
        &mut self,
        cmd: u8,
        sub: u8,
        param: u8,
        payload: &[u8],
    ) -> Result<Vec<u8>, u32> {
        match self.transport {
            Transport::Feature => self.feature(cmd, sub, param, payload),
            Transport::Interrupt => self.interrupt(cmd, sub, payload),
        }
    }

    fn feature(&mut self, cmd: u8, sub: u8, param: u8, payload: &[u8]) -> Result<Vec<u8>, u32> {
        unsafe {
            let mut buf = [0u8; REPORT_LEN];
            buf[0] = REPORT_ID;
            buf[2] = cmd;
            buf[4] = self.seq;
            buf[5] = (sub & 0x0F) | (param << 4);
            let n = payload.len().min(26);
            buf[6] = n as u8;
            buf[7..7 + n].copy_from_slice(&payload[..n]);
            self.seq = self.seq.wrapping_add(1);
            if HidD_SetFeature(
                self.handle,
                buf.as_mut_ptr() as *mut c_void,
                REPORT_LEN as u32,
            ) == 0
            {
                return Err(1);
            }
            // The stock driver waits 25 ms (15 ms for identify) after a
            // SetFeature, then polls GetFeature up to three times. Status 1
            // means "busy, retry after 100 ms", 2 means the mouse is offline.
            Sleep(if cmd == 0x30 { 15 } else { REPLY_DELAY_MS });
            for attempt in 0..MAX_POLLS {
                let mut rb = [0u8; REPORT_LEN];
                rb[0] = REPORT_ID;
                if HidD_GetFeature(
                    self.handle,
                    rb.as_mut_ptr() as *mut c_void,
                    REPORT_LEN as u32,
                ) == 0
                {
                    return Err(1);
                }
                match rb[3] {
                    0 => return Ok(rb[7..REPORT_LEN].to_vec()),
                    1 => {
                        if attempt + 1 < MAX_POLLS {
                            Sleep(BUSY_RETRY_MS);
                            continue;
                        }
                        return Err(2);
                    }
                    2 => return Err(3),
                    st => return Err(100 + st as u32),
                }
            }
            Err(2)
        }
    }

    fn interrupt(&mut self, cmd: u8, sub: u8, payload: &[u8]) -> Result<Vec<u8>, u32> {
        unsafe {
            let mut buf = [0u8; REPORT_LEN];
            buf[0] = cmd;
            buf[2] = sub;
            let n = payload.len().min(27);
            buf[3] = n as u8;
            buf[4..4 + n].copy_from_slice(&payload[..n]);
            let mut sum: u8 = 0;
            for b in &buf[4..31] {
                sum = sum.wrapping_add(*b);
            }
            buf[31] = sum;
            if !self.write_overlapped(&buf) {
                return Err(1);
            }
            let mut rb = [0u8; REPORT_LEN];
            if !self.read_overlapped(&mut rb) {
                return Err(2);
            }
            if rb[0] != cmd {
                return Err(3);
            }
            if rb[1] != 0 {
                return Err(100 + rb[1] as u32);
            }
            Ok(rb[2..].to_vec())
        }
    }

    unsafe fn write_overlapped(&mut self, data: &[u8]) -> bool {
        let mut ov = OVERLAPPED::new(self.ev);
        let mut wrote = 0u32;
        ResetEvent(self.ev);
        let r = WriteFile(
            self.handle,
            data.as_ptr() as *const c_void,
            data.len() as u32,
            &mut wrote,
            &mut ov as *mut _ as *mut c_void,
        );
        if r != 0 {
            return true;
        }
        if GetLastError() != ERROR_IO_PENDING {
            return false;
        }
        self.wait_overlapped(&mut ov, IO_TIMEOUT_MS, &mut wrote)
    }

    unsafe fn read_overlapped(&mut self, out: &mut [u8]) -> bool {
        let mut ov = OVERLAPPED::new(self.ev);
        let mut got = 0u32;
        ResetEvent(self.ev);
        let r = ReadFile(
            self.handle,
            out.as_mut_ptr() as *mut c_void,
            out.len() as u32,
            &mut got,
            &mut ov as *mut _ as *mut c_void,
        );
        if r != 0 {
            return true;
        }
        if GetLastError() != ERROR_IO_PENDING {
            return false;
        }
        self.wait_overlapped(&mut ov, READ_TIMEOUT_MS, &mut got)
    }

    unsafe fn wait_overlapped(
        &mut self,
        ov: &mut OVERLAPPED,
        timeout_ms: u32,
        transferred: &mut u32,
    ) -> bool {
        if WaitForSingleObject(self.ev, timeout_ms) != 0 {
            CancelIo(self.handle);
            return false;
        }
        GetOverlappedResult(self.handle, ov as *mut _ as *mut c_void, transferred, 0) != 0
    }

    /// Probes both transports; keeps the one whose identify reply matches.
    pub fn handshake(&mut self, _identify: [u8; 4]) -> Option<Info> {
        for t in [Transport::Feature, Transport::Interrupt] {
            self.transport = t;
            if let Ok(p) = self.transact(0x30, 1, 0, &[]) {
                if let Some(info) = parse_info(&p) {
                    // The stock parser does not validate an identify string;
                    // it accepts any successful 0x30 reply. Require a non-zero
                    // identify field so a stray zeroed report cannot pass.
                    if info.identify != [0, 0, 0, 0] {
                        return Some(info);
                    }
                }
            }
        }
        None
    }

    pub fn sync_info(&mut self) -> Option<Info> {
        self.transact(0x30, 1, 0, &[])
            .ok()
            .and_then(|p| parse_info(&p))
    }
}

/// Decodes the 0x30 identify / status reply.
///
/// Layout verified against `CDevSprime::GetDeviceInfo` / `GetPower` /
/// `GetOnline`: `[0..4]` identify, `[4..6]` firmware (little endian),
/// `[11]` battery percent, `[12]` status byte, `[14]` online flag.
fn parse_info(p: &[u8]) -> Option<Info> {
    if p.len() < 15 {
        return None;
    }
    let mut identify = [0u8; 4];
    identify.copy_from_slice(&p[0..4]);
    Some(Info {
        identify,
        fw: (p[5] as u16) << 8 | p[4] as u16,
        power: p[11],
        charging: p[12],
        online: p[14] != 0,
    })
}

fn read_wide_bounded(p: *const u16, max: usize) -> String {
    unsafe {
        let mut n = 0usize;
        let limit = max.min(512);
        while n < limit && *p.add(n) != 0 {
            n += 1;
        }
        let s = core::slice::from_raw_parts(p, n);
        String::from_utf16_lossy(s)
    }
}
