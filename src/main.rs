use dotenv::dotenv;
use rocket::fs::FileServer;
use rocket::tokio;
use rocket_db_pools::Database;
use rocket_prometheus::PrometheusMetrics;
use rocket_sentry::RocketSentry;

use finance::{
    db::{self, Logs},
    jobs, routes,
    templating::Template,
};

#[rocket::launch]
async fn rocket() -> _ {
    dotenv().ok();

    tokio::spawn(async {
        match jobs::run_scheduled_task().await {
            Ok(..) => println!("task scheduled successfully"),
            Err(e) => println!("error initiating task {}", e),
        };
    });

    let prometheus = PrometheusMetrics::new();

    rocket::build()
        .attach(Logs::init())
        .attach(db::migrations())
        .mount("/", routes::all())
        .register("/", routes::catchers())
        .mount("/", FileServer::from("static")) // Enable for development
        .attach(RocketSentry::fairing())
        .attach(Template::fairing())
        .attach(prometheus.clone())
        .mount("/metrics", prometheus)
}
