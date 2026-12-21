use super::*;
use crate::desk::{CaptureMode, Capturer, DisplayGeometry, RgbaFrame};
use openh264::formats::YUVSource as _;
use protobuf::Message as _;

struct PatternBackend;

impl Backend for PatternBackend {
    fn name(&self) -> &'static str {
        "test-pattern"
    }

    fn displays(&self) -> Result<Vec<DisplayGeometry>, ApiError> {
        Ok(vec![DisplayGeometry {
            index: 0,
            x: 0,
            y: 0,
            width: 64,
            height: 64,
            name: "pattern".into(),
            primary: true,
        }])
    }

    fn create_capturer(&self, _: u32) -> Result<Box<dyn Capturer>, ApiError> {
        Ok(Box::new(PatternCapture {
            display: self.displays()?.remove(0),
            light: false,
        }))
    }

    fn create_input(&self) -> Result<Box<dyn InputSink>, ApiError> {
        panic!("read-only pattern must not request input")
    }

    fn supports_input(&self) -> bool {
        false
    }
    fn supports_h264(&self) -> bool {
        true
    }
}

struct PatternCapture {
    display: DisplayGeometry,
    light: bool,
}

impl Capturer for PatternCapture {
    fn configure_encoder(&mut self, settings: EncoderSettings) {
        assert_eq!((settings.fps, settings.bitrate_bps), (15, 1_500_000));
    }

    fn geometry(&self) -> &DisplayGeometry {
        &self.display
    }
    fn mode(&self) -> CaptureMode {
        CaptureMode::Native
    }

    fn next_frame(&mut self, _: Duration) -> std::io::Result<RgbaFrame> {
        std::thread::sleep(Duration::from_millis(67));
        self.light = !self.light;
        Ok(RgbaFrame {
            display: 0,
            width: 64,
            height: 64,
            captured_at: SystemTime::now(),
            data: vec![if self.light { 235 } else { 20 }; 64 * 64 * 4],
        })
    }
}

#[tokio::test]
async fn managed_video_encodes_changing_pattern_and_audits_subscription() {
    let manager = DeskSessionManager::new(Arc::new(PatternBackend));
    let mut owner = super::tests::context();
    owner.principal.principal_id = "connector:pattern".into();
    owner.expires_at = SystemTime::now() + Duration::from_secs(30);
    manager.set_managed_policy(60, 15, 1500).unwrap();
    let started = Instant::now();
    let session = manager
        .create(
            &owner,
            "local",
            &CreateOptions {
                read_only: true,
                ..Default::default()
            },
        )
        .unwrap();
    let mut frames = tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            if let Ok(frames) = session.subscribe_frames() {
                break frames;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let start = manager.audit.next(None);
    assert_eq!(start["pending"]["event"]["kind"], "start");
    let mut decoder = openh264::decoder::Decoder::new().unwrap();
    let mut previous = None;
    let mut last_pts = -1;
    let mut changes = 0;
    let mut bytes = 0;
    let mut count = 0;
    let mut first = None;
    let mut second = None;
    loop {
        let packet = tokio::time::timeout(Duration::from_secs(2), frames.recv())
            .await
            .unwrap()
            .unwrap();
        let message = crate::proto::Message::parse_from_bytes(&packet).unwrap();
        let frame = &message.video_frame().h264s().frames[0];
        assert!(frame.pts > last_pts);
        last_pts = frame.pts;
        if first.is_none() && !frame.key {
            continue;
        }
        bytes += frame.data.len();
        count += 1;
        let decoded = decoder.decode(&frame.data).unwrap().unwrap();
        assert_eq!(decoded.dimensions(), (64, 64));
        let light = decoded.y()[0] > 128;
        if previous.is_some_and(|value| value != light) {
            changes += 1;
            second.get_or_insert_with(|| started.elapsed());
        }
        previous = Some(light);
        let elapsed = started.elapsed();
        if elapsed - *first.get_or_insert(elapsed) >= Duration::from_secs(15) {
            break;
        }
    }
    let elapsed = (started.elapsed() - first.unwrap()).as_secs_f64();
    let fps = f64::from(count - 1) / elapsed;
    let kbps = bytes as f64 * 8.0 / elapsed / 1000.0;
    println!("pattern fps={fps:.2} kbps={kbps:.2}");
    assert!((6.0..=16.0).contains(&fps));
    assert!(kbps > 0.0 && kbps <= 1500.0);
    assert!(changes >= 100);
    println!(
        "pattern first={:?} next={:?} changes={changes}",
        first.unwrap(),
        second.unwrap()
    );
    manager.set_managed_policy(1, 30, 3000).unwrap();
    tokio::time::timeout(Duration::from_secs(2), session.closed())
        .await
        .unwrap();
    session.join_worker(Duration::from_secs(2));
    let end = manager.audit.next(start["pending"]["id"].as_str());
    let event = &end["pending"]["event"];
    assert_eq!(event["kind"], "end");
    assert_eq!(event["reason"], "input_idle_timeout");
    assert_eq!(event["segment_id"], start["pending"]["event"]["segment_id"]);
}
