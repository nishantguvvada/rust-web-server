# HOW TO CREATE A WEB SERVER IN RUST?

## Dependencies

- Add actix-web = "4" to Cargo.toml

## Request handlers

```
// handlers having routing information attached directly using built-in macros
// allows to specify method and path
#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

// handlers that do not use routing macro
async fn manual_hello() -> impl Responder {
    HttpResponse::Ok().body("Hey there!")
}
```

## Create an App instance and register request handlers

```
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(hello)
            .service(echo)
            .route("/hey", web::get().to(manual_hello))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```
