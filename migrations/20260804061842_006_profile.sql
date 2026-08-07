-- Profile
CREATE TABLE IF NOT EXISTS profile (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    profile_key VARCHAR(100) NOT NULL UNIQUE,
    avatar_path TEXT,
    cover_image_path TEXT,
    email VARCHAR(255),
    location VARCHAR(150),
    full_name VARCHAR(150) NOT NULL,
    professional_title VARCHAR(200) NOT NULL,
    short_bio TEXT NOT NULL,
    long_bio TEXT,
    primary_cta_text VARCHAR(100),
    secondary_cta_text VARCHAR(100),
    availability_status VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);