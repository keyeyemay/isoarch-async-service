use crate::models::{RotateRequest, RotationResult};
use rand::RngExt;
use std::f64::consts::PI;
use tokio::time::{Duration, sleep};

pub const MIN_DELAY_SECONDS: u64 = 5;
pub const MAX_DELAY_SECONDS: u64 = 10;

/// Задержка отложенного действия: случайно от 5 до 10 секунд.
pub fn random_delay() -> u64 {
    rand::rng().random_range(MIN_DELAY_SECONDS..=MAX_DELAY_SECONDS)
}

/// Приведение угла к диапазону [0, 360) с округлением до сотых.
fn normalize(angle: f64) -> f64 {
    let rounded = (angle.rem_euclid(360.0) * 100.0).round() / 100.0;
    if rounded >= 360.0 { 0.0 } else { rounded }
}

/// Новое положение модели по предыдущему (углы в градусах):
///   x' = (x + 45 + 15·sin y) mod 360
///   y' = (y + 30 + 15·cos x) mod 360
/// Каждый угол зависит от обоих предыдущих, поэтому шаг поворота меняется от вызова к вызову:
/// по X — от 30° до 60°, по Y — от 15° до 45°.
pub fn next_rotation(rotation_x: f64, rotation_y: f64) -> (f64, f64) {
    let to_rad = PI / 180.0;
    let x = rotation_x + 45.0 + 15.0 * (rotation_y * to_rad).sin();
    let y = rotation_y + 30.0 + 15.0 * (rotation_x * to_rad).cos();
    (normalize(x), normalize(y))
}

/// Отложенное действие: ждёт `delay_seconds`, затем вычисляет новые углы.
pub async fn rotate(req: &RotateRequest, delay_seconds: u64, token: &str) -> RotationResult {
    sleep(Duration::from_secs(delay_seconds)).await;
    let (rotation_x, rotation_y) = next_rotation(req.rotation_x, req.rotation_y);
    RotationResult { token: token.to_string(), rotation_x, rotation_y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formula_uses_previous_position() {
        // sin 0 = 0, cos 0 = 1
        assert_eq!(next_rotation(0.0, 0.0), (45.0, 45.0));
        // sin 90° = 1, cos 90° = 0
        assert_eq!(next_rotation(90.0, 90.0), (150.0, 120.0));
    }

    #[test]
    fn angles_stay_in_range() {
        let (x, y) = next_rotation(350.0, 359.99);
        assert!((0.0..360.0).contains(&x) && (0.0..360.0).contains(&y));
        assert_eq!(normalize(-30.0), 330.0);
        assert_eq!(normalize(359.999), 0.0);
    }

    #[test]
    fn delay_is_between_5_and_10_seconds() {
        for _ in 0..100 {
            assert!((MIN_DELAY_SECONDS..=MAX_DELAY_SECONDS).contains(&random_delay()));
        }
    }

    #[tokio::test(start_paused = true)] // виртуальное время: тест не ждёт 5 секунд
    async fn rotate_waits_and_returns_result() {
        let req = RotateRequest { id: 1, rotation_x: 0.0, rotation_y: 0.0 };
        let started = tokio::time::Instant::now();
        let result = rotate(&req, 5, "IsoArch8").await;
        assert!(started.elapsed() >= Duration::from_secs(5));
        assert_eq!(result, RotationResult { token: "IsoArch8".into(), rotation_x: 45.0, rotation_y: 45.0 });
    }
}
