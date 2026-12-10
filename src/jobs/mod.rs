pub mod stock_update;

use tokio_cron_scheduler::{Job, JobScheduler, JobSchedulerError};

pub async fn run_scheduled_task() -> Result<(), JobSchedulerError> {
    let sched = JobScheduler::new().await?;

    sched
        .add(Job::new_async("0 0 1 * * *", |_uuid, _l| {
            Box::pin(async move {
                match stock_update::update().await {
                    Ok(..) => println!("task completed successfully"),
                    Err(e) => println!("error running task {}", e),
                };
            })
        })?)
        .await?;

    sched.start().await?;

    Ok(())
}
