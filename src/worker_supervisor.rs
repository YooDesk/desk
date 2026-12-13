use super::{select_session, start, Worker};
use crate::{business::BusinessHub, desk::engine::rpc};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::watch;

async fn clear(business: &Arc<BusinessHub>, worker: &mut Option<Worker>) {
    // 先取消正在进行的 IPC，使 close_all 的输入释放/隐私查询有界失败；
    // 全部旧业务关闭之前绝不连接下一代 worker。
    rpc::set_transport(None);
    let business = business.clone();
    let retired = worker.take();
    if let Err(err) = tokio::task::spawn_blocking(move || {
        business.desk.close_all("desktop_session_changed");
        drop(retired);
    })
    .await
    {
        tracing::error!(%err, "desktop worker cleanup task failed");
    }
}

pub async fn supervise(
    business: Arc<BusinessHub>,
    mut stop: watch::Receiver<bool>,
    sessions: watch::Receiver<u32>,
) {
    #[cfg(windows)]
    let mut sessions = sessions;
    #[cfg(target_os = "linux")]
    let _sessions = sessions;
    #[cfg(target_os = "linux")]
    let records = match super::process::records().and_then(|path| {
        super::process::recover(&path)?;
        Ok(path)
    }) {
        Ok(path) => path,
        Err(error) => {
            tracing::error!(%error,"worker records unavailable; HTTP remains available");
            return;
        }
    };
    let mut worker: Option<Worker> = None;
    let mut next_start = Instant::now();
    let mut tick = tokio::time::interval(Duration::from_secs(if cfg!(windows) { 1 } else { 2 }));
    while !*stop.borrow() {
        let (selected, changed) = select_session(worker.as_ref()).await;
        let failed = worker
            .as_mut()
            .is_some_and(|child| !rpc::worker_healthy() || !child.alive());
        if failed || changed {
            clear(&business, &mut worker).await;
            next_start = Instant::now();
            if failed {
                next_start += Duration::from_secs(5);
            }
        }
        if worker.is_none() && Instant::now() >= next_start {
            if let Some(session) = selected {
                #[cfg(windows)]
                let result = start(session, &mut stop).await;
                #[cfg(target_os = "linux")]
                let result = start(session, &mut stop, &records).await;
                match result {
                    Ok(child) => worker = Some(child),
                    Err(error) => {
                        clear(&business, &mut worker).await;
                        next_start = Instant::now() + Duration::from_secs(5);
                        tracing::warn!(%error,"desktop subprocess startup failed; HTTP remains available");
                    }
                }
            }
        }
        #[cfg(windows)]
        tokio::select! { _ = tick.tick() => {}, _ = sessions.changed() => {}, _ = stop.changed() => {} }
        #[cfg(target_os = "linux")]
        tokio::select! { _ = tick.tick() => {}, _ = stop.changed() => {} }
    }
    clear(&business, &mut worker).await;
    #[cfg(target_os = "linux")]
    {
        let _ = std::fs::remove_dir(&records);
        if let Some(parent) = records.parent() {
            let _ = std::fs::remove_dir(parent);
        }
    }
}
