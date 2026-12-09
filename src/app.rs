use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing.routes(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.trust_hosts(["aihope.fyi", "www.aihope.fyi", "aihope.laravel.cloud"]);
        })
}

pub fn create() -> Application {
    configure().create()
}
