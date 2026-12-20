#![no_std]
#![forbid(unsafe_code)]

pub fn local_day() -> Option<flow_domain::Day> {
    let time = winsafe::GetLocalTime();
    flow_domain::Day::new(time.wYear, time.wMonth, time.wDay)
}
