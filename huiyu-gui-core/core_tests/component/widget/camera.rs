#[cfg(test)]
mod tests {
    use super::*;

    /// **advice §1.1 门禁**：运行期停用后 `open` 必须拒受理并给出可读原因，恢复后档位还原。
    ///
    /// 判据选「拒受理 + 原因可读」而不是「设备没被打开」：单测环境无摄像头，后者无法区分
    /// 「被开关拦下」与「本来就没设备」；而 `supported()`/`error()` 两个读数足以钉住开关生效。
    #[test]
    fn runtime_switch_refuses_open_and_reports_reason() {
        let prev = Camera::set_enabled(false);
        assert!(!Camera::is_enabled());
        // 停用期：先拿到读数，再立刻恢复档位（不让全局开关在并行测试里多停留一瞬）。
        let refused = Camera::open("__advice_1_1", 0, 640, 480, 30);
        let reason = Camera::error("__advice_1_1");
        let supported_while_off = Camera::supported();
        Camera::set_enabled(prev);

        assert!(!refused, "停用期 open 必须拒受理");
        assert!(!supported_while_off, "停用期 supported 必须报 false（页面据此给文案）");
        let msg = reason.unwrap_or_default();
        assert!(msg.contains("停用"), "被拒原因要能直接读懂，实际：{msg}");
        assert!(
            !CAMERAS.lock().unwrap().contains_key("__advice_1_1"),
            "被拒的 open 不得在实例表里留半开记录"
        );
        assert!(Camera::is_enabled(), "恢复后档位必须还原");
        Camera::close("__advice_1_1");
    }

    /// 记录交帧的流层句柄 mock（A3/S3 门禁）。
    struct RecordingLayer {
        pushed: Mutex<Vec<(u32, u32)>>,
        accept: bool,
    }
    impl StreamHandle for RecordingLayer {
        fn push_frame(&self, _rgba: &[u8], w: u32, h: u32) -> bool {
            if self.accept {
                self.pushed.lock().unwrap().push((w, h));
            }
            self.accept
        }
        fn set_rect(&self, _x: f32, _y: f32, _w: f32, _h: f32) {}
        fn seq(&self) -> u64 { self.pushed.lock().unwrap().len() as u64 }
    }

    /// **A3 门禁**：挂了流层后 `deliver_frame` 必须走 GPU 直传——帧进层纹理、
    /// `gpu_painted_seq` 追平 frame_seq（tick 据此跳过搬运，避免双份显示），且 capture 仍可读。
    #[test]
    fn deliver_frame_uses_gpu_stream_and_marks_gpu_painted_seq() {
        let shared = Arc::new(Mutex::new(CameraShared::new()));
        shared.lock().unwrap().open = true;
        let layer = Arc::new(RecordingLayer { pushed: Mutex::new(Vec::new()), accept: true });
        let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> =
            Arc::new(Mutex::new(Some(layer.clone() as Arc<dyn StreamHandle>)));

        let used_gpu = deliver_frame(&shared, &slot, Arc::new(vec![255u8; 4 * 4]), 2, 2, 123, None);

        assert!(used_gpu, "已挂流层应走 GPU 直传");
        assert_eq!(layer.pushed.lock().unwrap().as_slice(), &[(2, 2)], "帧应送进层纹理");
        let s = shared.lock().unwrap();
        assert_eq!(s.frame_seq, 1);
        assert_eq!(s.gpu_painted_seq, 1, "GPU 帧必须标记，tick 才不会重复搬运");
        assert!(s.frame.is_some(), "capture() 仍须能读到最新帧");
    }

    /// **CPU 兜底门禁**：未挂流层 / 层拒绝时 `deliver_frame` 只写共享状态，
    /// `gpu_painted_seq` 保持 0（帧留给 tick 搬运），与改造前语义逐位一致。
    #[test]
    fn deliver_frame_falls_back_to_cpu_when_no_stream() {
        for with_rejecting_layer in [false, true] {
            let shared = Arc::new(Mutex::new(CameraShared::new()));
            shared.lock().unwrap().open = true;
            let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> = Arc::new(Mutex::new(None));
            if with_rejecting_layer {
                let rejecting = Arc::new(RecordingLayer { pushed: Mutex::new(Vec::new()), accept: false });
                *slot.lock().unwrap() = Some(rejecting as Arc<dyn StreamHandle>);
            }

            let used_gpu = deliver_frame(&shared, &slot, Arc::new(vec![255u8; 4]), 1, 1, 7, None);

            assert!(!used_gpu, "无流层/层拒绝应回落 CPU");
            let s = shared.lock().unwrap();
            assert_eq!(s.frame_seq, 1, "CPU 兜底仍须写帧序号供 tick 消费");
            assert_eq!(s.gpu_painted_seq, 0, "CPU 帧不得标记 GPU，否则 tick 跳过搬运画面停旧帧");
        }
    }

    /// **S5 门禁**：原始分辨率帧与预览帧同帧号、同时间戳，尺寸各自保留。
    /// 采集线程预降采样到预览尺寸（2x2）后，capture_full 仍应拿到原始 4x4 与全量像素。
    #[test]
    fn capture_full_keeps_original_size_and_shares_frame_seq() {
        let shared = Arc::new(Mutex::new(CameraShared::new()));
        shared.lock().unwrap().open = true;
        let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> = Arc::new(Mutex::new(None));

        let preview = Arc::new(vec![9u8; 4 * 2 * 2]); // 2x2 预览帧
        let original = (Arc::new(vec![7u8; 4 * 4 * 4]), 4u32, 4u32); // 4x4 原始帧
        deliver_frame(&shared, &slot, preview, 2, 2, 555, Some(original));

        let s = shared.lock().unwrap();
        let prev = s.frame.as_ref().unwrap();
        let full = s.full_frame.as_ref().unwrap();
        assert_eq!((prev.width, prev.height), (2, 2), "预览帧是降采样尺寸");
        assert_eq!((full.width, full.height), (4, 4), "原始帧保留采集分辨率");
        assert_eq!(full.rgba.len(), 4 * 4 * 4, "原始帧是全量像素");
        assert_eq!(prev.frame_seq, full.frame_seq, "两路必须同帧号，供应用侧对齐");
        assert_eq!(prev.frame_seq, s.frame_seq);
        assert_eq!(prev.timestamp_us, full.timestamp_us);
        assert_eq!(full.timestamp_us, 555);
    }

    /// **S5 门禁**：无原始帧传入时 full_frame 保持 None（未绑定采集路径零副作用）。
    #[test]
    fn capture_full_stays_none_without_full_frame() {
        let shared = Arc::new(Mutex::new(CameraShared::new()));
        shared.lock().unwrap().open = true;
        let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> = Arc::new(Mutex::new(None));
        deliver_frame(&shared, &slot, Arc::new(vec![255u8; 4]), 1, 1, 0, None);
        assert!(shared.lock().unwrap().full_frame.is_none());
    }
}
