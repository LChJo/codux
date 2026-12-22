//! Database work stays on the host. The protocol carries a project and profile
//! identity; it cannot supply a database path, a connection string or a wrapper.
use super::{DBConnectionProfile, db_profiles_file_path_in, load_profiles};
use crate::remote::operations::{Journal, answer};
use codux_protocol::workspace::*;
use rusqlite::{
    Connection, OpenFlags,
    hooks::{AuthAction, AuthContext, Authorization},
    params_from_iter,
    types::{Value, ValueRef},
};
use serde_json::{Value as Json, json};
use std::path::Path;

pub(crate) fn profile(root: &Path, project: &str, id: &str) -> Option<DBConnectionProfile> {
    load_profiles(&db_profiles_file_path_in(root.to_path_buf()))?
        .into_iter()
        .find(|p| p.id == id && p.project_id == project)
}

fn args(q: &DbQuery) -> Option<Vec<Value>> {
    q.params
        .iter()
        .map(|v| {
            Some(match v {
                Json::Null => Value::Null,
                Json::Bool(b) => Value::Integer(i64::from(*b)),
                Json::Number(n) if n.is_i64() => Value::Integer(n.as_i64()?),
                Json::Number(n) if n.is_f64() => Value::Real(n.as_f64()?),
                Json::String(s) => Value::Text(s.clone()),
                _ => return None,
            })
        })
        .collect()
}

// A second line of defence in addition to SQLITE_OPEN_READ_ONLY, query_only
// and sqlite3_stmt_readonly. Keep both operations within the declared profile.
// BEGIN/COMMIT are executed by this module outside user statements.
fn authorize(ctx: AuthContext<'_>) -> Authorization {
    use AuthAction::*;
    match ctx.action {
        Attach { .. }
        | Detach { .. }
        | Transaction { .. }
        | Savepoint { .. }
        | CreateVtable { .. }
        | DropVtable { .. }
        | Unknown { .. } => Authorization::Deny,
        Pragma {
            pragma_name,
            pragma_value,
        } if pragma_value.is_some()
            && !matches!(
                pragma_name.to_ascii_lowercase().as_str(),
                "table_info"
                    | "table_xinfo"
                    | "index_list"
                    | "index_info"
                    | "index_xinfo"
                    | "foreign_key_list"
            ) =>
        {
            Authorization::Deny
        }
        Function { function_name } if function_name.eq_ignore_ascii_case("load_extension") => {
            Authorization::Deny
        }
        _ => Authorization::Allow,
    }
}

fn cell(v: ValueRef<'_>) -> Json {
    match v {
        ValueRef::Null => Json::Null,
        ValueRef::Integer(n) => json!(n),
        ValueRef::Real(n) => json!(n),
        ValueRef::Text(s) => json!(String::from_utf8_lossy(s)),
        ValueRef::Blob(bytes) => json!({"bytes":bytes}),
    }
}

pub(crate) fn query(root: &Path, request: &DbQuery, allowed: bool) -> DbRows {
    use OperationState::*;
    let empty = |state| DbRows {
        state,
        columns: vec![],
        rows: vec![],
    };
    if !allowed {
        return empty(Forbidden);
    }
    let Some(config) = profile(root, &request.project_id, &request.profile_id) else {
        return empty(Forbidden);
    };
    if config.engine != "sqlite" {
        return empty(Unsupported);
    }
    let Some(args) = args(request) else {
        return empty(Failed);
    };
    let run = || -> rusqlite::Result<DbRows> {
        let conn = Connection::open_with_flags(&config.database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conn.pragma_update(None, "query_only", true)?;
        conn.authorizer(Some(authorize));
        let mut statement = conn.prepare(&request.statement)?;
        if !statement.readonly() || statement.column_count() == 0 {
            return Ok(empty(Forbidden));
        }
        let columns: Vec<String> = statement
            .column_names()
            .into_iter()
            .map(str::to_owned)
            .collect();
        let mut cursor = statement.query(params_from_iter(args))?;
        let mut rows = Vec::new();
        while let Some(row) = cursor.next()? {
            let values = (0..columns.len())
                .map(|i| row.get_ref(i).map(cell))
                .collect::<rusqlite::Result<_>>()?;
            rows.push(values);
        }
        Ok(DbRows {
            state: Applied,
            columns,
            rows,
        })
    };
    run().unwrap_or_else(|_| empty(Failed))
}

pub(crate) fn execute(
    journal: &Journal<'_>,
    request: &DbExecute,
    allowed: bool,
) -> Result<WriteResult, String> {
    use OperationState::*;
    let q = &request.query;
    let key = OperationQuery {
        kind: DB_EXECUTE.into(),
        project_id: q.project_id.clone(),
        resource_id: q.profile_id.clone(),
        operation_id: request.operation_id.clone(),
    };
    let result = |state| answer(&key, state, None);
    if !allowed {
        return Ok(result(Forbidden));
    }
    let Some(config) = profile(journal.root, &q.project_id, &q.profile_id) else {
        return Ok(result(Forbidden));
    };
    if config.read_only {
        return Ok(result(Forbidden));
    }
    if config.engine != "sqlite" {
        return Ok(result(Unsupported));
    }
    journal.execute(&key, request, || {
        let Some(values) = args(q) else {
            return Ok(result(Failed));
        };
        let Ok(mut conn) =
            Connection::open_with_flags(&config.database, OpenFlags::SQLITE_OPEN_READ_WRITE)
        else {
            return Ok(result(Failed));
        };
        let Ok(tx) = conn.transaction() else {
            return Ok(result(Failed));
        };
        tx.authorizer(Some(authorize));
        let change = tx.prepare(&q.statement).and_then(|mut statement| {
            if statement.readonly() || statement.column_count() != 0 {
                return Err(rusqlite::Error::ExecuteReturnedResults);
            }
            statement.execute(params_from_iter(values))
        });
        tx.authorizer(None::<fn(AuthContext<'_>) -> Authorization>);
        let Ok(count) = change else {
            return Ok(result(if tx.rollback().is_ok() {
                Failed
            } else {
                Unknown
            }));
        };
        if tx.commit().is_err() {
            return Ok(result(Unknown));
        }
        Ok(WriteResult {
            affected_rows: Some(count as u64),
            ..result(Applied)
        })
    })
}
