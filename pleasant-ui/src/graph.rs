//! Domain-neutral graph coordinates and semantic edit actions.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Viewport {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn from_tuple(rect: (f32, f32, f32, f32)) -> Self {
        Self::new(rect.0, rect.1, rect.2, rect.3)
    }

    pub fn to_normalized(self, x: f32, y: f32) -> (f32, f32) {
        (
            (x - self.x) / self.width.max(1.0),
            1.0 - (y - self.y) / self.height.max(1.0),
        )
    }

    pub fn to_normalized_clamped(self, x: f32, y: f32) -> (f32, f32) {
        let (x, y) = self.to_normalized(x, y);
        (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
    }

    pub fn from_normalized(self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.width, self.y + (1.0 - y) * self.height)
    }

    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.width && y >= self.y && y <= self.y + self.height
    }
}

pub trait AxisMapping {
    fn value_to_position(&self, value: f64) -> f64;
    fn position_to_value(&self, position: f64) -> f64;
}

/// Standard 10-tick logarithmic frequency grid used by EQ and analyzer graphs.
pub const LOG_FREQ_TICKS: [(f64, &str); 10] = [
    (20.0, "20"),
    (50.0, "50"),
    (100.0, "100"),
    (200.0, "200"),
    (500.0, "500"),
    (1_000.0, "1k"),
    (2_000.0, "2k"),
    (5_000.0, "5k"),
    (10_000.0, "10k"),
    (20_000.0, "20k"),
];

#[derive(Clone, Copy, Debug)]
pub struct LogFrequencyAxis {
    pub minimum_hz: f64,
    pub maximum_hz: f64,
}

impl AxisMapping for LogFrequencyAxis {
    fn value_to_position(&self, value: f64) -> f64 {
        let minimum = self.minimum_hz.max(1.0e-9);
        ((value.max(minimum).ln() - minimum.ln())
            / (self.maximum_hz.max(minimum).ln() - minimum.ln()).max(f64::EPSILON))
        .clamp(0.0, 1.0)
    }

    fn position_to_value(&self, position: f64) -> f64 {
        let minimum = self.minimum_hz.max(1.0e-9);
        (minimum.ln()
            + position.clamp(0.0, 1.0) * (self.maximum_hz.max(minimum).ln() - minimum.ln()))
        .exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_round_trips_and_flips_y() {
        let viewport = Viewport::new(10.0, 20.0, 200.0, 100.0);
        let point = viewport.from_normalized(0.25, 0.75);
        assert_eq!(point, (60.0, 45.0));
        assert_eq!(viewport.to_normalized(point.0, point.1), (0.25, 0.75));
    }

    #[test]
    fn axes_round_trip() {
        let logarithmic = LogFrequencyAxis {
            minimum_hz: 20.0,
            maximum_hz: 20_000.0,
        };
        for frequency in [20.0, 100.0, 1_000.0, 20_000.0] {
            let log_back = logarithmic.position_to_value(logarithmic.value_to_position(frequency));
            assert!((log_back - frequency).abs() / frequency < 1.0e-10);
        }
    }
}
