use actix_web::{web, App, HttpResponse, HttpServer, middleware::Logger};
use actix_cors::Cors;
use std::sync::Arc;
use crate::config::AppConfig;
use crate::analysis::{ContentAnalyzer, AnalysisDepth};
use crate::types::{AnalyzeRequest, FixRequest};

async fn handle_analyze(analyzer: web::Data<Arc<ContentAnalyzer>>, req: web::Json<AnalyzeRequest>) -> HttpResponse {
    let depth = req.depth.clone().unwrap_or(AnalysisDepth::Fast);
    
    match analyzer.analyze_video(&req.video_path, depth).await {
        Ok(report) => HttpResponse::Ok().json(report),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

async fn handle_fix(_analyzer: web::Data<Arc<ContentAnalyzer>>, _req: web::Json<FixRequest>) -> HttpResponse {
    HttpResponse::Ok().json("Fix initiated")
}

pub struct ApiServer {
    config: Arc<AppConfig>,
    enable_gpu: bool,
}

impl ApiServer {
    pub fn new(config: Arc<AppConfig>, enable_gpu: bool, _workers: usize) -> Self {
        Self { config, enable_gpu }
    }

    pub async fn run(&self, bind_address: String) -> anyhow::Result<()> {
        // Initialize analyzer once
        let analyzer = Arc::new(ContentAnalyzer::new(self.config.clone(), self.enable_gpu).await?);
        let analyzer_data = web::Data::new(analyzer);

        println!("Starting API server on: {}", bind_address);

        HttpServer::new(move || {
            let cors = Cors::default()
                .allow_any_origin()
                .allow_any_method()
                .allow_any_header()
                .max_age(3600);

            App::new()
                .wrap(cors)
                .wrap(Logger::default())
                .app_data(analyzer_data.clone())
                .route("/health", web::get().to(|| async { HttpResponse::Ok().body("OK") }))
                .route("/analyze", web::post().to(handle_analyze))
                .route("/fix", web::post().to(handle_fix))
        })
        .bind(bind_address)?
        .run()
        .await?;

        Ok(())
    }
}
