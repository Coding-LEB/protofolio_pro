-- Profile
CREATE TABLE IF NOT EXISTS profile (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    profile_key VARCHAR(100) NOT NULL UNIQUE,
    avatar_path TEXT,
    cover_image_path TEXT,
    email VARCHAR(255),
    location VARCHAR(150),
    availability_status VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);