//! Foundational GPS sample validation for the experimental kiosk.
//! This is not road matching or a production navigation engine.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpsFix {
    pub latitude: f64,
    pub longitude: f64,
    pub speed_mps: f64,
    pub course_deg: Option<f64>,
    pub horizontal_accuracy_m: f64,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixError {
    InvalidLatitude,
    InvalidLongitude,
    InvalidSpeed,
    InvalidCourse,
    InvalidAccuracy,
    FutureTimestamp,
    Stale,
}

impl GpsFix {
    /// Validates ranges and freshness. Thresholds are supplied by the caller.
    pub fn validate(&self, now_ms: u64, max_age_ms: u64) -> Result<(), FixError> {
        if !self.latitude.is_finite() || !(-90.0..=90.0).contains(&self.latitude) {
            return Err(FixError::InvalidLatitude);
        }
        if !self.longitude.is_finite() || !(-180.0..=180.0).contains(&self.longitude) {
            return Err(FixError::InvalidLongitude);
        }
        if !self.speed_mps.is_finite() || self.speed_mps < 0.0 {
            return Err(FixError::InvalidSpeed);
        }
        if let Some(course) = self.course_deg {
            if !course.is_finite() || !(0.0..360.0).contains(&course) {
                return Err(FixError::InvalidCourse);
            }
        }
        if !self.horizontal_accuracy_m.is_finite() || self.horizontal_accuracy_m < 0.0 {
            return Err(FixError::InvalidAccuracy);
        }
        let age = now_ms.checked_sub(self.timestamp_ms).ok_or(FixError::FutureTimestamp)?;
        if age > max_age_ms {
            return Err(FixError::Stale);
        }
        Ok(())
    }

    pub fn speed_mph(&self) -> f64 {
        self.speed_mps * 2.236_936_292_054_4
    }
}

/// Signed shortest rotation from one valid compass bearing to another.
/// The exact 180-degree tie rotates counterclockwise.
pub fn shortest_rotation_deg(from: f64, to: f64) -> Option<f64> {
    if !from.is_finite() || !to.is_finite()
        || !(0.0..360.0).contains(&from) || !(0.0..360.0).contains(&to) {
        return None;
    }
    Some((to - from + 180.0).rem_euclid(360.0) - 180.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> GpsFix {
        GpsFix {
            latitude: 32.0, longitude: -81.0, speed_mps: 10.0,
            course_deg: Some(359.0), horizontal_accuracy_m: 4.0,
            timestamp_ms: 1_000,
        }
    }

    #[test]
    fn valid_fix_and_speed_conversion() {
        let fix = sample();
        assert_eq!(fix.validate(1_200, 500), Ok(()));
        assert!((fix.speed_mph() - 22.3693629).abs() < 0.00001);
    }

    #[test]
    fn rejects_stale_and_future_fixes() {
        assert_eq!(sample().validate(1_501, 500), Err(FixError::Stale));
        assert_eq!(sample().validate(999, 500), Err(FixError::FutureTimestamp));
    }

    #[test]
    fn rejects_invalid_coordinates_and_course() {
        let mut fix = sample();
        fix.latitude = f64::NAN;
        assert_eq!(fix.validate(1_200, 500), Err(FixError::InvalidLatitude));
        fix = sample();
        fix.course_deg = Some(360.0);
        assert_eq!(fix.validate(1_200, 500), Err(FixError::InvalidCourse));
    }

    #[test]
    fn handles_heading_wraparound() {
        assert_eq!(shortest_rotation_deg(359.0, 1.0), Some(2.0));
        assert_eq!(shortest_rotation_deg(1.0, 359.0), Some(-2.0));
        assert_eq!(shortest_rotation_deg(f64::NAN, 1.0), None);
    }
}
