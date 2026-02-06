CREATE TABLE IF NOT EXISTS audit_reports (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    mint_address VARCHAR(44) NOT NULL,
    risk_score INT NOT NULL,
    is_mintable BOOLEAN NOT NULL DEFAULT FALSE,
    is_freezable BOOLEAN NOT NULL DEFAULT FALSE,
    is_lp_locked BOOLEAN NOT NULL DEFAULT FALSE,
    top_holders_percent DECIMAL(5,2),
    audited_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (mint_address) REFERENCES token_candidates(mint_address) ON DELETE CASCADE,
    INDEX idx_audit_mint (mint_address),
    INDEX idx_audit_score (risk_score)
);
