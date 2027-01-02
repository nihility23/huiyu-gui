#[cfg(test)]
mod tests {
    use super::*;

    /// 类名映射（纯函数，不依赖设备）。
    #[test]
    fn class_label_covers_common_classes() {
        let mut info = UsbDeviceInfo {
            id: "0000:0000:test".to_string(),
            vendor_id: 0x046d,
            product_id: 0xc52b,
            serial_number: None,
            manufacturer: None,
            product: None,
            bus: "0".to_string(),
            device_address: None,
            class_code: 0x03,
            subclass_code: 0,
            protocol_code: 0,
            interfaces: vec![0],
        };
        assert_eq!(info.class_label(), "人机接口 HID");
        assert_eq!(info.vid_pid(), "046d:c52b");
        info.class_code = 0xff;
        assert_eq!(info.class_label(), "厂商自定义");
    }

    /// 打开不存在的 id：必须返回 false 并留下可读错误，而不是 panic。
    #[test]
    fn open_unknown_device_reports_error() {
        if !Usb::supported() {
            return;
        }
        let id = "0000:0000:no-such-usb-device";
        assert!(!Usb::open(id));
        let error = Usb::error(id).unwrap_or_default();
        assert!(!error.is_empty(), "失败必须给出原因");
        assert!(!Usb::is_open(id));
    }
}
