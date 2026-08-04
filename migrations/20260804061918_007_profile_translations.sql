-- Profile Translations
CREATE TABLE IF NOT EXISTS profile_translations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    profile_id UUID NOT NULL REFERENCES profile(id) ON DELETE CASCADE,
    locale VARCHAR(10) NOT NULL,
    full_name VARCHAR(150) NOT NULL,
    professional_title VARCHAR(200) NOT NULL,
    short_bio TEXT NOT NULL,
    long_bio TEXT,
    primary_cta_text VARCHAR(100),
    secondary_cta_text VARCHAR(100),
    UNIQUE (profile_id, locale)
);