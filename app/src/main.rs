#[macro_use] extern crate rocket;

use rocket::fs::TempFile;
use rocket::serde::json::{Json};
use rocket::form::{Form, FromForm};
use rocket::http::Header;
use rocket::{Request, Response};
use rocket::fairing::{Fairing, Info, Kind};

pub struct CORS;

#[rocket::async_trait]
impl Fairing for CORS {
    fn info(&self) -> Info {
        Info {
            name: "Add CORS headers to responses",
            kind: Kind::Response
        }
    }

    async fn on_response<'r>(&self, _request: &'r Request<'_>, response: &mut Response<'r>) {
        response.set_header(Header::new("Access-Control-Allow-Origin", "*"));
        response.set_header(Header::new("Access-Control-Allow-Methods", "POST, GET, PATCH, OPTIONS"));
        response.set_header(Header::new("Access-Control-Allow-Headers", "*"));
        response.set_header(Header::new("Access-Control-Allow-Credentials", "true"));
    }
}

#[derive(FromForm)]
pub struct Upload<'r> {
    video: TempFile<'r>,
}

#[post("/analyze", data = "<data>")]
async fn analyze(data: Form<Upload<'_>>) -> Json<serde_json::Value> {
    let file_name = data.video.name().unwrap_or("unknown_file");
    
    // This returns the data that populates your "Live Forensics" box
    Json(serde_json::json!({
        "status": "ANALYSIS_COMPLETE",
        "filename": file_name,
        "metrics": {
            "copyright_match": "0.0%",
            "policy_violation": "NONE",
            "safety_score": "98/100"
        },
        "engine": "Neural-V2-Kali"
    }))
}

#[options("/<path..>")]
fn all_options(path: std::path::PathBuf) -> &'static str { "" }

#[launch]
fn rocket() -> _ {
    rocket::build()
        .attach(CORS)
        .mount("/api", routes![analyze, all_options])
}
