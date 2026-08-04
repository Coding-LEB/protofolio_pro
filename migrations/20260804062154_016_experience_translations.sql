-- Experience Translations
CREATE TABLE IF NOT EXISTS experience_translations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    experience_id UUID NOT NULL REFERENCES experiences(id) ON DELETE CASCADE,
    locale VARCHAR(10) NOT NULL,
    job_title VARCHAR(200) NOT NULL,
    description TEXT,
    responsibilities TEXT,
    UNIQUE (experience_id, locale)
);