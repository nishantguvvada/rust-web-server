HOW TO CREATE A WEB SERVER IN RUST?

# Dependencies

- Add actix-web = "4" to Cargo.toml

# Request handlers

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

# Create an App instance and register request handlers

```
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| { // || is a closure in Rust - similar to lambda function in python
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

- HttpServer::new() expects a lambda function/closure that builds a new App, because Actix runs multiple worker threads, and each worker thread needs its own copy of the App. So instead of passing a single App, you pass a factory function that Actix can call multiple times to generate multiple instances.

# Application

- All actix-web servers are built around the App instance. It is used for registering routes and stores application state shared across all handlers within the same scope.
- An application's scope acts as a namespace for all routes

```
// prefixes 'app' to all resources and routes attached to it
App::new().service(web::scope("/app").route("/index.html"), web::get().to(handler_name))
// an application with the /app prefix and an index.html resource is created. This resource is available through the /app/index.html url.
```

# State

- Application state is shared with all routes and resources within the same scope.
- State can be accessed with web::Data<T>

# Shared Mutable State

- HttpServer accepts an application factory rather than an instance. HttpServer constructs an application instance for each thread.
- If we want to share data between different threads, a shareable object should be used: Send + Sync

```
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Note: web::Data created _outside_ HttpServer::new closure
    let counter = web::Data::new(AppStateWithCounter {
        counter: Mutex::new(0),
    });

    HttpServer::new(move || {
        // move counter into the closure
        App::new()
            .app_data(counter.clone()) // <- register the created data
            .route("/", web::get().to(index))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

- State initialized inside the closure passed to HttpServer::new is local to the worker thread and may become de-synced if modified.
- To achieve globally shared state, it must be created outside of the closure passed to HttpServer::new and moved/cloned in.
