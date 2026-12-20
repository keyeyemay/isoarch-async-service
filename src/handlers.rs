use crate::{
    calculation::{random_delay, rotate},
    models::{RotateAccepted, RotateRequest, RotationResult},
    server::Settings,
};
use actix_web::{HttpResponse, post, web};
use reqwest::Client;
use tokio::spawn;

/// Общие для обработчиков настройки и HTTP-клиент к основному сервису.
#[derive(Clone)]
pub struct AppState {
    pub settings: Settings,
    pub client: Client,
}

/// Единственный HTTP-метод сервиса. Сразу отвечает 202 Accepted, а поворот выполняется в фоне.
#[post("/rotate")]
async fn handle_rotate(req: web::Json<RotateRequest>, state: web::Data<AppState>) -> HttpResponse {
    let req = req.into_inner();
    if !req.rotation_x.is_finite() || !req.rotation_y.is_finite() {
        return HttpResponse::UnprocessableEntity()
            .json(serde_json::json!({ "message": "rotation_x and rotation_y must be finite numbers" }));
    }
    let delay_seconds = random_delay();
    println!(
        "[rotate] service {}: X={} Y={}, result in {} s",
        req.id, req.rotation_x, req.rotation_y, delay_seconds
    );
    let id = req.id;
    start_rotation(req, delay_seconds, state.get_ref().clone());
    HttpResponse::Accepted().json(RotateAccepted {
        id,
        delay_seconds,
        message: "Rotation accepted, the result will be sent to the main service".to_string(),
    })
}

/// Запуск отложенного действия в отдельной задаче tokio: обработчик не ждёт её завершения.
pub fn start_rotation(req: RotateRequest, delay_seconds: u64, state: AppState) {
    spawn(async move {
        let result = rotate(&req, delay_seconds, &state.settings.token).await;
        match send_result(&state, req.id, &result).await {
            Ok(()) => println!(
                "[rotate] service {}: sent X={} Y={}",
                req.id, result.rotation_x, result.rotation_y
            ),
            Err(err) => eprintln!("[rotate] service {}: failed to send result: {err}", req.id),
        }
    });
}

/// Внесение результата в основной сервис: PUT /services/{id}/rotation. В БД сервис не обращается.
pub async fn send_result(state: &AppState, id: i32, result: &RotationResult) -> Result<(), reqwest::Error> {
    let url = format!("{}/services/{}/rotation", state.settings.main_service_url, id);
    state.client.put(url).json(result).send().await?.error_for_status()?;
    Ok(())
}

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(handle_rotate);
}
