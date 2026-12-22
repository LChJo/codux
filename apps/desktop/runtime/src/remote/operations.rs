//! A request id correlates a wire reply. An operation id identifies a user
//! intent even after reconnect. The journal stores a digest, never SQL,
//! credentials, trigger messages or the contents of uploaded files.
use super::{OperationQuery, OperationState, WriteResult};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::path::Path;

pub(crate) struct Journal<'a> {
    pub root: &'a Path,
    pub host: &'a str,
    pub instance: &'a str,
    pub device: &'a str,
}

pub(crate) fn digest(value: &impl serde::Serialize) -> Result<Vec<u8>, String> {
    let data = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    Ok(Sha256::digest(data).to_vec())
}

fn error(e: rusqlite::Error) -> String {
    format!("Workspace store error: {e}")
}
pub(crate) fn answer(
    q: &OperationQuery,
    state: OperationState,
    revision: Option<u64>,
) -> WriteResult {
    WriteResult {
        operation_id: q.operation_id.clone(),
        state,
        revision,
        affected_rows: None,
    }
}

impl Journal<'_> {
    pub fn open(&self) -> Result<Connection, String> {
        let db = Connection::open(self.root.join("machine-workspace.sqlite3")).map_err(error)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS intents (
            identity BLOB PRIMARY KEY, signature BLOB NOT NULL, instance TEXT NOT NULL, result TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS workspace_values (
            resource BLOB PRIMARY KEY, revision INTEGER NOT NULL, data TEXT NOT NULL
        );").map_err(error)?;
        Ok(db)
    }

    fn key(&self, q: &OperationQuery) -> Result<Vec<u8>, String> {
        if self.device.is_empty() || self.host.is_empty() || q.operation_id.trim().is_empty() {
            return Err("Missing workspace operation identity".into());
        }
        digest(&(self.host, self.device, q))
    }

    fn find(
        &self,
        db: &Connection,
        q: &OperationQuery,
        signature: Option<&[u8]>,
    ) -> Result<Option<WriteResult>, String> {
        let row = db
            .query_row(
                "SELECT signature,instance,result FROM intents WHERE identity=?1",
                [self.key(q)?],
                |row| {
                    Ok((
                        row.get::<_, Vec<u8>>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(error)?;
        let Some((existing, instance, data)) = row else {
            return Ok(None);
        };
        if signature.is_some_and(|s| s != existing) {
            return Ok(Some(answer(q, OperationState::Conflict, None)));
        }
        let mut result: WriteResult = serde_json::from_str(&data).map_err(|e| e.to_string())?;
        if result.state == OperationState::Pending && instance != self.instance {
            result.state = OperationState::Unknown
        }
        Ok(Some(result))
    }

    #[cfg(test)]
    pub(super) fn save_pending_for_test(&self, q: &OperationQuery, body: &impl serde::Serialize) {
        self.save(
            &self.open().unwrap(),
            q,
            &digest(body).unwrap(),
            &answer(q, OperationState::Pending, None),
        )
        .unwrap()
    }

    pub fn status(&self, q: &OperationQuery) -> Result<WriteResult, String> {
        Ok(self
            .find(&self.open()?, q, None)?
            .unwrap_or_else(|| answer(q, OperationState::Unknown, None)))
    }

    fn save(
        &self,
        db: &Connection,
        q: &OperationQuery,
        signature: &[u8],
        result: &WriteResult,
    ) -> Result<(), String> {
        let data = serde_json::to_string(result).map_err(|e| e.to_string())?;
        db.execute(
            "INSERT INTO intents(identity,signature,instance,result) VALUES (?1,?2,?3,?4)
            ON CONFLICT(identity) DO UPDATE SET result=excluded.result",
            params![self.key(q)?, signature, self.instance, data],
        )
        .map_err(error)?;
        Ok(())
    }

    /// The scheduler or an external database cannot share this transaction.
    /// Persist Pending before dispatch. An interrupted write is never replayed.
    pub fn execute(
        &self,
        q: &OperationQuery,
        request: &impl serde::Serialize,
        run: impl FnOnce() -> Result<WriteResult, String>,
    ) -> Result<WriteResult, String> {
        let signature = digest(request)?;
        let mut db = self.open()?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        if let Some(prior) = self.find(&tx, q, Some(&signature))? {
            return Ok(prior);
        }
        self.save(
            &tx,
            q,
            &signature,
            &answer(q, OperationState::Pending, None),
        )?;
        tx.commit().map_err(error)?;
        let outcome = run();
        let record = outcome
            .as_ref()
            .cloned()
            .unwrap_or_else(|_| answer(q, OperationState::Unknown, None));
        self.save(&db, q, &signature, &record)?;
        outcome
    }

    pub fn load(&self, resource: &[u8]) -> Result<(u64, serde_json::Value), String> {
        Self::read_value(&self.open()?, resource)
    }

    fn read_value(db: &Connection, resource: &[u8]) -> Result<(u64, serde_json::Value), String> {
        let row = db
            .query_row(
                "SELECT revision,data FROM workspace_values WHERE resource=?1",
                [resource],
                |row| Ok((row.get::<_, u64>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(error)?;
        match row {
            Some((revision, data)) => Ok((
                revision,
                serde_json::from_str(&data).map_err(|e| e.to_string())?,
            )),
            None => Ok((0, serde_json::Value::Null)),
        }
    }

    pub fn compare_and_write(
        &self,
        q: &OperationQuery,
        resource: &[u8],
        revision: u64,
        request: &impl serde::Serialize,
        patch: impl FnOnce(serde_json::Value) -> Result<serde_json::Value, String>,
    ) -> Result<WriteResult, String> {
        let signature = digest(request)?;
        let mut db = self.open()?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        if let Some(prior) = self.find(&tx, q, Some(&signature))? {
            return Ok(prior);
        }
        let (current, old) = Self::read_value(&tx, resource)?;
        let result = if current != revision {
            answer(q, OperationState::Conflict, Some(current))
        } else {
            let next = current + 1;
            let value = patch(old)?;
            tx.execute(
                "INSERT INTO workspace_values(resource,revision,data) VALUES (?1,?2,?3)
                ON CONFLICT(resource) DO UPDATE SET revision=excluded.revision,data=excluded.data",
                params![resource, next, value.to_string()],
            )
            .map_err(error)?;
            answer(q, OperationState::Applied, Some(next))
        };
        self.save(&tx, q, &signature, &result)?;
        tx.commit().map_err(error)?;
        Ok(result)
    }
}
