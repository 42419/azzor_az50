//! HID transport + AZ50 command protocol.
use crate::sys::*;
use core::ffi::c_void;
use core::ptr;

pub const REPORT_LEN: usize = 33;
pub const REPORT_ID: u8 = 0x0F;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Transport { Feature, Interrupt }

pub struct Device {
    pub handle: HANDLE,
    pub vid: u16,
    pub pid: u16,
    pub path: String,
    pub product: String,
    pub transport: Transport,
    seq: u8,
    ev: HANDLE,
}

#[derive(Default, Clone)]
pub struct Info {
    pub identify: [u8; 4],
    pub fw: u16,
    pub power: u8,
    pub charging: u8,
    pub online: u8,
    pub raw: Vec<u8>,
}

extern "system" {
    fn HidD_SetOutputReport(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
}
#[link(name = "hid")]
extern "system" {
    #[link_name = "HidD_SetOutputReport"]
    fn _hid_set_output(h: HANDLE, buf: *mut c_void, len: u32) -> i32;
}

impl Device {
    pub fn enumerate() -> Vec<(String, u16, u16, String)> {
        unsafe {
            let mut guid = GUID { d1: 0, d2: 0, d3: 0, d4: [0; 8] };
            HidD_GetHidGuid(&mut guid);
            let set = SetupDiGetClassDevsW(&guid, ptr::null(), ptr::null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
            if set == INVALID_HANDLE_VALUE { return Vec::new(); }
            let mut out = Vec::new();
            let mut idx = 0u32;
            loop {
                let mut did = SP_DEVICE_INTERFACE_DATA {
                    cbSize: core::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                    InterfaceClassGuid: guid, Flags: 0, Reserved: 0,
                };
                if SetupDiEnumDeviceInterfaces(set, ptr::null_mut(), &guid, idx, &mut did) == 0 { break; }
                idx += 1;
                let mut need = 0u32;
                SetupDiGetDeviceInterfaceDetailW(set, &mut did, ptr::null_mut(), 0, &mut need, ptr::null_mut());
                if need == 0 || need > 4096 { continue; }
                let mut buf = vec![0u8; need as usize];
                (*(buf.as_mut_ptr() as *mut u32)) = 6; // cbSize for 64-bit
                if SetupDiGetDeviceInterfaceDetailW(set, &mut did, buf.as_mut_ptr() as *mut c_void, need, &mut need, ptr::null_mut()) == 0 { continue; }
                let path_ptr = buf[4..].as_ptr() as *const u16;
                let path = read_wide(path_ptr);
                let h = CreateFileW(path_ptr, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE,
                    ptr::null_mut(), OPEN_EXISTING, 0, ptr::null_mut());
                if h == INVALID_HANDLE_VALUE { continue; }
                let mut attrs = HIDD_ATTRIBUTES { Size: core::mem::size_of::<HIDD_ATTRIBUTES>() as u32, ..Default::default() };
                let mut caps = HIDP_CAPS::default();
                let mut pp: *mut c_void = ptr::null_mut();
                let ok = HidD_GetAttributes(h, &mut attrs) != 0;
                let ok2 = HidD_GetPreparsedData(h, &mut pp) != 0;
                let ok3 = ok2 && HidP_GetCaps(pp, &mut caps) != 0;
                if ok2 { HidD_FreePreparsedData(pp); }
                let mut namebuf = [0u16; 128];
                let mut product = String::new();
                if HidD_GetProductString(h, namebuf.as_mut_ptr() as *mut c_void, 256) != 0 {
                    product = read_wide(namebuf.as_ptr());
                }
                CloseHandle(h);
                if ok && ok3 && (caps.InputReportByteLength as usize) >= REPORT_LEN {
                    out.push((path, attrs.VendorID, attrs.ProductID, product));
                }
            }
            SetupDiDestroyDeviceInfoList(set);
            out
        }
    }

    pub fn open(path: &str, vid: u16, pid: u16) -> Option<Device> {
        unsafe {
            let h = CreateFileW(wide(path).as_ptr(), GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE, ptr::null_mut(), OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED, ptr::null_mut());
            if h == INVALID_HANDLE_VALUE { return None; }
            let ev = CreateEventW(ptr::null_mut(), 1, 0, ptr::null());
            let mut d = Device { handle: h, vid, pid, path: path.to_string(), product: String::new(),
                transport: Transport::Feature, seq: 0, ev };
            d.transport = Transport::Feature;
            Some(d)
        }
    }

    pub fn close(&mut self) {
        unsafe { if self.handle != INVALID_HANDLE_VALUE && !self.handle.is_null() { CloseHandle(self.handle); } }
        self.handle = ptr::null_mut();
    }

    /// Send one command, return payload bytes on success.
    pub fn transact(&mut self, cmd: u8, sub: u8, param: u8, payload: &[u8]) -> Result<Vec<u8>, u32> {
        match self.transport {
            Transport::Feature => self.feature(cmd, sub, param, payload),
            Transport::Interrupt => self.interrupt(cmd, sub, payload),
        }
    }

    fn feature(&mut self, cmd: u8, sub: u8, param: u8, payload: &[u8]) -> Result<Vec<u8>, u32> {
        unsafe {
            let mut buf = [0u8; REPORT_LEN];
            buf[0] = REPORT_ID;
            buf[1] = 0;
            buf[2] = cmd;
            buf[3] = 0;
            buf[4] = self.seq;
            buf[5] = (sub & 0x0F) | (param << 4);
            buf[6] = payload.len().min(26) as u8;
            let n = payload.len().min(26);
            buf[7..7 + n].copy_from_slice(&payload[..n]);
            self.seq = self.seq.wrapping_add(1);
            if HidD_SetFeature(self.handle, buf.as_mut_ptr() as *mut c_void, REPORT_LEN as u32) == 0 {
                return Err(1);
            }
            for attempt in 0..3 {
                Sleep(*[20u32, 20, 100].get(attempt).unwrap_or(&20));
                let mut rb = [0u8; REPORT_LEN];
                rb[0] = REPORT_ID;
                if HidD_GetFeature(self.handle, rb.as_mut_ptr() as *mut c_void, REPORT_LEN as u32) == 0 {
                    continue;
                }
                let st = rb[3];
                if st == 0 {
                    return Ok(rb[7..].to_vec());
                } else if st == 1 || st == 2 {
                    continue;
                } else {
                    return Err(100 + st as u32);
                }
            }
            Err(2)
        }
    }

    fn interrupt(&mut self, cmd: u8, sub: u8, payload: &[u8]) -> Result<Vec<u8>, u32> {
        unsafe {
            let mut buf = [0u8; REPORT_LEN];
            buf[0] = cmd;
            buf[1] = 0;
            buf[2] = sub;
            buf[3] = payload.len().min(27) as u8;
            let n = payload.len().min(27);
            buf[4..4 + n].copy_from_slice(&payload[..n]);
            let mut sum: u8 = 0;
            for b in &buf[4..31] { sum = sum.wrapping_add(*b); }
            buf[31] = sum;
            if !self.write_overlapped(&buf) { return Err(1); }
            let mut rb = [0u8; REPORT_LEN];
            if !self.read_overlapped(&mut rb) { return Err(2); }
            if rb[0] != cmd { return Err(3); }
            if rb[1] != 0 { return Err(100 + rb[1] as u32); }
            Ok(rb[2..].to_vec())
        }
    }

    unsafe fn write_overlapped(&mut self, data: &[u8]) -> bool {
        #[repr(C)] struct OV { internal: usize, internal_high: usize, offset: u32, offset_high: u32, event: HANDLE }
        let mut ov = OV { internal: 0, internal_high: 0, offset: 0, offset_high: 0, event: self.ev };
        let mut wrote = 0u32;
        ResetEvent(self.ev);
        let r = WriteFile(self.handle, data.as_ptr() as *const c_void, data.len() as u32, &mut wrote, &mut ov as *mut _ as *mut c_void);
        if r == 0 {
            let e = GetLastError();
            if e != 997 { return false; }
            if WaitForSingleObject(self.ev, 1000) != 0 { CancelIo(self.handle); return false; }
            if GetOverlappedResult(self.handle, &mut ov as *mut _ as *mut c_void, &mut wrote, 0) == 0 { return false; }
        }
        true
    }

    unsafe fn read_overlapped(&mut self, out: &mut [u8]) -> bool {
        #[repr(C)] struct OV { internal: usize, internal_high: usize, offset: u32, offset_high: u32, event: HANDLE }
        let mut ov = OV { internal: 0, internal_high: 0, offset: 0, offset_high: 0, event: self.ev };
        let mut got = 0u32;
        ResetEvent(self.ev);
        let r = ReadFile(self.handle, out.as_mut_ptr() as *mut c_void, out.len() as u32, &mut got, &mut ov as *mut _ as *mut c_void);
        if r == 0 {
            let e = GetLastError();
            if e != 997 { return false; }
            if WaitForSingleObject(self.ev, 500) != 0 { CancelIo(self.handle); return false; }
            if GetOverlappedResult(self.handle, &mut ov as *mut _ as *mut c_void, &mut got, 0) == 0 { return false; }
        }
        true
    }

    /// Probe both transports; keep the one whose identify matches.
    pub fn handshake(&mut self, identify: [u8; 4]) -> Option<Info> {
        for t in [Transport::Feature, Transport::Interrupt] {
            self.transport = t;
            if let Ok(p) = self.transact(0x30, 1, 0, &[]) {
                if p.len() >= 12 {
                    let mut id = [0u8; 4];
                    id.copy_from_slice(&p[0..4]);
                    let ident_ok = identify == [0, 0, 0, 0] || id == identify;
                    if ident_ok || p.iter().any(|b| *b != 0) {
                        return Some(Info {
                            identify: id,
                            fw: (p[5] as u16) << 8 | p[4] as u16,
                            power: p[9],
                            charging: p[8],
                            online: p[10],
                            raw: p,
                        });
                    }
                }
            }
        }
        None
    }

    pub fn sync_info(&mut self) -> Option<Info> {
        if let Ok(p) = self.transact(0x30, 1, 0, &[]) {
            if p.len() >= 12 {
                let mut id = [0u8; 4];
                id.copy_from_slice(&p[0..4]);
                return Some(Info { identify: id, fw: (p[5] as u16) << 8 | p[4] as u16,
                    power: p[9], charging: p[8], online: p[10], raw: p });
            }
        }
        None
    }
}

fn read_wide(p: *const u16) -> String {
    unsafe {
        let mut n = 0usize;
        while *p.add(n) != 0 && n < 512 { n += 1; }
        let s = core::slice::from_raw_parts(p, n);
        String::from_utf16_lossy(s)
    }
}
