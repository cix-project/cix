use cix_native::{
    core::incremental::{IncrementalEncoder, IncrementalState},
    core::{self, NativeOptions},
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[test]
fn cancelled_encoder_with_pending_output_requires_reset_for_fresh_archive() {
    let cancellation = Arc::new(AtomicBool::new(false));
    let options = NativeOptions {
        cancellation: Some(cancellation.clone()),
        ..NativeOptions::default()
    };
    let mut encoder = IncrementalEncoder::new(options).unwrap();

    let abandoned = b"abandoned archive body";
    let mut output = [0_u8; 1024];
    let initial = encoder.process(abandoned, &mut output).unwrap();
    assert_eq!(initial.consumed, abandoned.len());
    let pending = encoder.flush(&mut output[..1]).unwrap();
    assert_eq!(pending.state, IncrementalState::NeedsOutput);
    assert_eq!(pending.produced, 1);

    cancellation.store(true, Ordering::Release);
    output.fill(0xa5);
    let cancelled = encoder.finish(&mut output).unwrap_err();
    assert!(cancelled
        .to_string()
        .contains("incremental stream cancelled"));
    assert_eq!(output, [0xa5; 1024], "must not drain pending bytes");

    cancellation.store(false, Ordering::Release);
    let latched = encoder.finish(&mut output).unwrap_err();
    assert!(latched.to_string().contains("must be reset after an error"));
    assert_eq!(output, [0xa5; 1024], "clearing the flag is not a reset");

    encoder.reset().unwrap();
    let fresh = b"fresh archive after explicit reset";
    let initial = encoder.process(fresh, &mut output).unwrap();
    assert_eq!(initial.consumed, fresh.len());
    let mut archive = output[..initial.produced].to_vec();
    let final_progress = encoder.finish(&mut output).unwrap();
    assert_eq!(final_progress.state, IncrementalState::Finished);
    archive.extend_from_slice(&output[..final_progress.produced]);

    assert_eq!(
        core::decode_buffer(&archive, &NativeOptions::default()).unwrap(),
        fresh,
        "reset must discard abandoned input, pending bytes and digest state"
    );
}
