#[cfg(test)]
mod tests {
    use crate::{PartyError, Service};
    use bene_core::limit::Set;
    use bene_store::{MemoryStore, Store};
    use std::sync::Arc;

    #[tokio::test]
    async fn concurrent_join_respects_capacity() {
        let store = Arc::new(MemoryStore::new()) as Arc<dyn Store>;
        let limits = Set {
            max_members: 8,
            max_ops_per_month: 1_000_000,
            rate_per_minute: 1000,
            ..Set::default_limits()
        };
        let svc = Arc::new(Service {
            store: store.clone(),
            limits,
        });
        let host = "aaaaaaaaaaaaaaaa";
        let view = svc.create(host, "Host").await.unwrap();
        let code = view.code.clone();
        let mut handles = Vec::new();
        for i in 0..7 {
            let svc = Arc::clone(&svc);
            let code = code.clone();
            handles.push(tokio::spawn(async move {
                let sid = format!("bbbbbbbbbbbb{:04}", i);
                svc.join(&code, &sid, &format!("U{i}")).await
            }));
        }
        for h in handles {
            h.await.unwrap().unwrap();
        }
        let err = svc
            .join(&code, "cccccccccccccccc", "Extra")
            .await
            .unwrap_err();
        assert_eq!(err, PartyError::Full);
    }
}