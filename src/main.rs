use actix_web::{HttpResponse, HttpServer, Responder, get, App, web};
use serde_json::json;

struct AppState {
    app_name: String
}

// handlers having routing information attached directly using built-in macros
// allows to specify method and path
#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[get("/name")]
async fn name(data: web::Data<AppState>) -> impl Responder {
    let app_name = &data.app_name;
    HttpResponse::Ok().json(json!({"response":app_name}))
}


// handlers that do not use routing macro
async fn manual_hello() -> impl Responder {
    HttpResponse::Ok().body("Hey there!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| { // || is a closure in Rust - similar to lambda function in python
        App::new()
            .app_data(web::Data::new(AppState {
                app_name: String::from("Actix Web")
            }))
            .service(hello)
            .service(name)
            .route("/hey", web::get().to(manual_hello))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}