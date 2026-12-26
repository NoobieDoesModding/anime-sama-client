//! Analytic damped motion, in seconds. No clock, renderer or allocator required.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
}

impl Spring {
    pub const fn at(value: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
        }
    }
    pub fn step(&mut self, target: f32, dt: f32) -> f32 {
        if dt <= 0.0 || !dt.is_finite() {
            return self.value;
        }
        #[cfg(not(any(target_os = "none", target_os = "freebsd")))]
        {
            let x = self.value - target;
            let v = self.velocity;
            let decay = (-21.0 * dt).exp();
            let (s, c) = (14.0 * dt).sin_cos();
            self.value = target + decay * (x * c + (v + 21.0 * x) * s / 14.0);
            self.velocity = decay * (v * c - (21.0 * v + 637.0 * x) * s / 14.0);
        }
        // Bare-metal builds have no libm. Integrate the same damped ODE in bounded steps.
        #[cfg(any(target_os = "none", target_os = "freebsd"))]
        {
            let mut left = dt.min(0.128);
            while left > 0. {
                let h = left.min(0.004);
                self.velocity += ((target - self.value) * 637. - 42. * self.velocity) * h;
                self.value += self.velocity * h;
                left -= h;
            }
        }
        if (self.value - target).abs() < 0.0005 && self.velocity.abs() < 0.005 {
            *self = Self::at(target);
        }
        self.value
    }
}
/// Cubic Bernstein polynomial with endpoints 0 and 1.
pub fn bezier(t: f32, a: f32, b: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let u = 1.0 - t;
    t * (3.0 * u * (u * a + t * b) + t * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_independent() {
        let mut a = Spring::default();
        for _ in 0..6 {
            a.step(1.0, 1.0 / 60.0);
        }
        let mut b = Spring::default();
        for _ in 0..12 {
            b.step(1.0, 1.0 / 120.0);
        }
        assert!((a.value - b.value).abs() < 1e-5);
        assert_eq!(a.step(1.0, 1.0), 1.0);
        assert_eq!(bezier(1.0, 0.2, 0.8), 1.0);
    }
}
