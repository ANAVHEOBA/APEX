CREATE TABLE social_signals (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    token_address VARCHAR(255) NOT NULL,
    sentiment_score VARCHAR(50) NOT NULL, -- POSITIVE, NEGATIVE, NEUTRAL
    sentiment_confidence INT NOT NULL, -- 0-100
    sentiment_reasoning TEXT,
    tweet_count INT DEFAULT 0,
    raw_data JSON, -- Store the raw analysis or tweet snippets
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    INDEX idx_token_address (token_address),
    INDEX idx_created_at (created_at)
);
