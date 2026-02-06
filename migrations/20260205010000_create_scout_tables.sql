CREATE TABLE IF NOT EXISTS token_candidates (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    mint_address VARCHAR(44) NOT NULL UNIQUE,
    symbol VARCHAR(20) NOT NULL,
    name VARCHAR(100) NOT NULL,
    decimals TINYINT UNSIGNED NOT NULL,
    supply VARCHAR(100),
    verified BOOLEAN DEFAULT FALSE,
    discovered_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_symbol (symbol),
    INDEX idx_verified (verified)
);

CREATE TABLE IF NOT EXISTS market_snapshots (
    id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
    mint_address VARCHAR(44) NOT NULL,
    price_usd DECIMAL(20, 10) NOT NULL,
    volume_24h DECIMAL(20, 2) NOT NULL,
    liquidity DECIMAL(20, 2) NOT NULL,
    price_change_24h DECIMAL(10, 2),
    market_cap DECIMAL(20, 2),
    holder_count INT UNSIGNED,
    snapshot_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (mint_address) REFERENCES token_candidates(mint_address) ON DELETE CASCADE,
    INDEX idx_mint_snapshot (mint_address, snapshot_at DESC)
);
