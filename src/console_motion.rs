//! Standalone object linked into the native console frontends.
#![no_std]
mod animation;
use animation::Spring;

/// # Safety
/// Caller provides a unique, initialized state and a valid target in thousandths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anime_advance(state: *mut Spring, milli: i32, ms: u32) {
    let spring = unsafe { &mut *state };
    spring.step(milli as f32 * 0.001, ms as f32 * 0.001);
}

#[unsafe(no_mangle)]
pub extern "C" fn anime_ease(milli: u32) -> u32 {
    (animation::bezier(milli as f32 * 0.001, 1., 1.) * 1000.) as u32
}
