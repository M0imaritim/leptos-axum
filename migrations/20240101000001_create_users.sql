-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users table
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email VARCHAR(255) UNIQUE NOT NULL,
    phone VARCHAR(20) UNIQUE NOT NULL,
    password_hash VARCHAR(255),
    full_name VARCHAR(255) NOT NULL,
    profile_photo_url TEXT,
    is_runner BOOLEAN DEFAULT FALSE,
    is_verified_runner BOOLEAN DEFAULT FALSE,
    runner_available BOOLEAN DEFAULT FALSE,
    runner_latitude DECIMAL(10, 8),
    runner_longitude DECIMAL(11, 8),
    google_id VARCHAR(255) UNIQUE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Indexes for performance
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_phone ON users(phone);
CREATE INDEX idx_users_google_id ON users(google_id);
CREATE INDEX idx_users_is_runner ON users(is_runner) WHERE is_runner = TRUE;
CREATE INDEX idx_users_runner_available ON users(runner_available) WHERE runner_available = TRUE;
CREATE INDEX idx_users_location ON users(runner_latitude, runner_longitude) WHERE is_runner = TRUE;

-- Function to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Trigger to automatically update updated_at
CREATE TRIGGER update_users_updated_at
    BEFORE UPDATE ON users
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Add constraint to ensure password_hash is set for non-OAuth users
ALTER TABLE users ADD CONSTRAINT check_password_or_oauth
    CHECK (password_hash IS NOT NULL OR google_id IS NOT NULL);
