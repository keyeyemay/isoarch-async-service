use serde::{Deserialize, Serialize};

/// Запрос от основного сервиса (или из Insomnia): услуга и её текущее положение 3D-модели.
#[derive(Debug, Clone, Deserialize)]
pub struct RotateRequest {
    pub id: i32,
    /// Текущий угол поворота вокруг оси X, градусы.
    pub rotation_x: f64,
    /// Текущий угол поворота вокруг оси Y, градусы.
    pub rotation_y: f64,
}

/// Немедленный ответ сервиса: задача принята, результат придёт через `delay_seconds`.
#[derive(Debug, Serialize)]
pub struct RotateAccepted {
    pub id: i32,
    pub delay_seconds: u64,
    pub message: String,
}

/// Результат, который сервис вносит в основной сервис: PUT /services/{id}/rotation.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RotationResult {
    /// Псевдоавторизация: константный ключ на 8 байт, основной сервис сверяет его через if.
    pub token: String,
    pub rotation_x: f64,
    pub rotation_y: f64,
}
