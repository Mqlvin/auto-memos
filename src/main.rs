use std::{collections::HashMap, fs, future, process::exit, sync::Arc};

use text_placeholder::Template;
use tokio_cron_scheduler::{Job, JobScheduler};

mod config;
mod helper;
use config::*;

use crate::helper::{add_memo, format_day};

#[tokio::main]
async fn main() {

    let yaml_string = fs::read_to_string("./schedule.yml").unwrap_or_else(|err| {
        eprintln!("Error loading config file: {}", err);
        exit(1);
    });

    let config: AppConfig = serde_saphyr::from_str(yaml_string.as_str()).unwrap_or_else(|err| {
        eprintln!("Error parsing config file: {}", err);
        exit(1);
    });


    let scheduler = JobScheduler::new().await.unwrap();

    let app_globals = Arc::new(AppGlobals { url: config.url, token: config.token });
    let client = Arc::new(reqwest::Client::new());

    for job in config.jobs {
        let app_globals = Arc::clone(&app_globals);
        let job_data = Arc::new(job.clone());
        let client = Arc::clone(&client);

        let job = match Job::new_async(helper::normalize_cron(&job.schedule), {
            move |_uuid, _locked| {
                let app_globals = Arc::clone(&app_globals);
                let job_data = Arc::clone(&job_data);
                let client = Arc::clone(&client);

                Box::pin(async move {
                    // todo: this needs serious cleaning
                    let mut map = HashMap::new();
                    let time = format_day();
                    map.insert("date", time.as_str());
                    map.insert("test", "hello");

                    let filled_text = Template::new(&job_data.text).fill_with_hashmap(&map);
                    add_memo(&client, &app_globals.url, &app_globals.token, &filled_text, &job_data.visibility).await.unwrap_or_else(|err| eprintln!("{}", err));
                })
            }
        }) {
            Ok(val) => val,
            Err(err) => {
                eprintln!("Error creating async task: {} error", err);
                std::process::exit(1);
            }
        };

        scheduler.add(job).await.unwrap();
    }
    scheduler.start().await.unwrap();

    future::pending::<()> ().await;
}
