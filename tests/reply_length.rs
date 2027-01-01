use {
    ddc::{Ddc, ErrorCode},
    ddc_i2c::{Error, I2cDdc},
    std::io,
};

/// An I2C device that always answers with the same bytes.
struct FakeMonitor([u8; 11]);

impl i2c::Master for FakeMonitor {
    type Error = io::Error;
}

impl i2c::Address for FakeMonitor {
    fn set_slave_address(&mut self, _addr: u16, _tenbit: bool) -> io::Result<()> {
        Ok(())
    }
}

impl i2c::ReadWrite for FakeMonitor {
    fn i2c_read(&mut self, data: &mut [u8]) -> io::Result<usize> {
        data.copy_from_slice(&self.0);
        Ok(data.len())
    }

    fn i2c_write(&mut self, _data: &[u8]) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn valid_reply() {
    let reply = [0x6e, 0x88, 0x02, 0x00, 0x10, 0x00, 0x00, 0x64, 0x00, 0x4a, 0x8a];
    let value = I2cDdc::new(FakeMonitor(reply)).get_vcp_feature(0x10).unwrap();
    assert_eq!((value.value(), value.maximum()), (74, 100));
}

#[test]
fn reply_without_room_for_checksum() {
    // Claims 9 data bytes, which fill the 11 byte buffer and leave no checksum byte.
    let reply = [0x6e, 0x89, 0x02, 0x00, 0x10, 0x00, 0x00, 0x64, 0x00, 0x4a, 0x8b];
    match I2cDdc::new(FakeMonitor(reply)).get_vcp_feature(0x10) {
        Err(Error::Ddc(ErrorCode::InvalidLength)) => (),
        other => panic!("expected InvalidLength, got {:?}", other),
    }
}
