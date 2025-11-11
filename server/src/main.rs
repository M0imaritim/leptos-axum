use axum::Router;
use leptos::prelude::*;
use leptos_axum::{generate_route_list, LeptosRoutes};
use app::*;
use server::{app, config::Config, db};
use dotenvy::dotenv;
use leptos::logging::log;
use clap::Parser;
use tracing_subscriber::prelude::*;


#[derive(Parser, Debug)]
#[command(name = "runsafi-server")]
#[command(about = "RunSafi errands platform server", long_about = None)]
struct Args {
    /// Run as background worker only
    #[arg(long)]
    worker: bool,

    /// Port to bind to (default: 8080)
    #[arg(short, long)]
    port: Option<u16>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "info, server=debug,sqlx=warn".into()),)
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = Args::parse();    
    let config = Config::from_env()?;
    tracing::info!("Configuration loaded");
    let pool = db::create_pool(&config.database_url).await.unwrap();

    sqlx::migrate!("../migrations")
        .run(&pool)
        .await
        .expect("Failed to migrate the database");

    if args.worker {
        println!("Starting worker...");
        return Ok(());
    }
    let port = args.port.unwrap_or(config.port);
    let addr = format!("0.0.0.0:{port}");
    // let leptos_options = config.leptos_options;
    
    let app = create_app(pool, config).await?;

    

    // run our app with hyper
    // `axum::Server` is a re-export of `hyper::Server`
    log!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await?;

    Ok(())
}

