use crate::services::error::{AppResult, AppError};
use crate::modules::auditor::model::AuditReport;
use sqlx::{Pool, MySql};
use rust_decimal::Decimal;

pub async fn create_audit_report(
    pool: &Pool<MySql>,
    mint_address: &str,
    risk_score: i32,
    is_mintable: bool,
    is_freezable: bool,
    is_lp_locked: bool,
    top_holders_percent: Option<Decimal>,
) -> AppResult<u64> {
    let result = sqlx::query!(
        r#"
        INSERT INTO audit_reports (mint_address, risk_score, is_mintable, is_freezable, is_lp_locked, top_holders_percent)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
        mint_address,
        risk_score,
        is_mintable,
        is_freezable,
        is_lp_locked,
        top_holders_percent
    )
    .execute(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(result.last_insert_id())
}

pub async fn get_report_by_mint(pool: &Pool<MySql>, mint_address: &str) -> AppResult<Option<AuditReport>> {
    let report = sqlx::query_as!(
        AuditReport,
        r#"
        SELECT id, mint_address, risk_score, is_mintable as "is_mintable!: bool", is_freezable as "is_freezable!: bool", is_lp_locked as "is_lp_locked!: bool", top_holders_percent, audited_at as "audited_at!",
        alpha_decision, alpha_confidence, alpha_reasoning
        FROM audit_reports
        WHERE mint_address = ?
        ORDER BY audited_at DESC
        LIMIT 1
        "#,
        mint_address
    )
    .fetch_optional(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(report)
}

pub async fn update_alpha_decision(
    pool: &Pool<MySql>,
    report_id: u64,
    decision: &str,
    confidence: i32,
    reasoning: &str,
) -> AppResult<()> {
    sqlx::query!(
        r#"
        UPDATE audit_reports
        SET alpha_decision = ?, alpha_confidence = ?, alpha_reasoning = ?
        WHERE id = ?
        "#,
        decision,
        confidence,
        reasoning,
        report_id
    )
    .execute(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(())
}

pub async fn get_pending_alpha_audits(pool: &Pool<MySql>, limit: i64) -> AppResult<Vec<AuditReport>> {
    let reports = sqlx::query_as!(
        AuditReport,
        r#"
        SELECT id, mint_address, risk_score, is_mintable as "is_mintable!: bool", is_freezable as "is_freezable!: bool", is_lp_locked as "is_lp_locked!: bool", top_holders_percent, audited_at as "audited_at!",
        alpha_decision, alpha_confidence, alpha_reasoning
        FROM audit_reports
        WHERE risk_score >= 50 
        AND alpha_decision IS NULL
        ORDER BY audited_at DESC
        LIMIT ?
        "#,
        limit
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(reports)
}

pub async fn get_confirmed_buys(pool: &Pool<MySql>, limit: i64) -> AppResult<Vec<AuditReport>> {
    let reports = sqlx::query_as!(
        AuditReport,
        r#"
        SELECT id, mint_address, risk_score, is_mintable as "is_mintable!: bool", is_freezable as "is_freezable!: bool", is_lp_locked as "is_lp_locked!: bool", top_holders_percent, audited_at as "audited_at!",
        alpha_decision, alpha_confidence, alpha_reasoning
        FROM audit_reports
        WHERE alpha_decision = 'BUY'
        ORDER BY audited_at ASC
        LIMIT ?
        "#,
        limit
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(reports)
}
