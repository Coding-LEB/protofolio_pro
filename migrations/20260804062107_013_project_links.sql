-- Project Links
CREATE TABLE IF NOT EXISTS project_links (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    label VARCHAR(100) NOT NULL,
    url TEXT NOT NULL,
    link_type VARCHAR(50) NOT NULL,
    display_order INTEGER NOT NULL DEFAULT 0
);
