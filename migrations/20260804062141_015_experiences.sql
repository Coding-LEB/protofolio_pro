-- Experiences
CREATE TABLE IF NOT EXISTS experiences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    company_name VARCHAR(200) NOT NULL,
    company_url TEXT,
    start_date DATE NOT NULL,
    end_date DATE,
    is_current BOOLEAN NOT NULL DEFAULT FALSE,
    display_order INTEGER NOT NULL DEFAULT 0,
    job_title VARCHAR(200) NOT NULL,
    description TEXT,
    responsibilities TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT experiences_dates_check
        CHECK (end_date IS NULL OR end_date >= start_date),

    CONSTRAINT experiences_current_check
        CHECK (NOT is_current OR end_date IS NULL)
);
