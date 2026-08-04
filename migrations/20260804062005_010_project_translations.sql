-- Project Translations
CREATE TABLE IF NOT EXISTS project_translations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    locale VARCHAR(10) NOT NULL,
    title VARCHAR(200) NOT NULL,
    short_description TEXT NOT NULL,
    full_description TEXT,
    role VARCHAR(150),
    challenge TEXT,
    solution TEXT,
    results TEXT,

    UNIQUE (project_id, locale)
);