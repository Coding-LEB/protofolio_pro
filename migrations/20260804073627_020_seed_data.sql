-- ============================================
-- Seed: Initial Owner Role and Permissions
-- ============================================

DO
$$
DECLARE
    v_owner_role_id UUID;
BEGIN
    INSERT INTO roles (name, description)
    VALUES ('owner','System owner with full access')
    ON CONFLICT (name)
    DO UPDATE SET
        description = EXCLUDED.description
        RETURNING id
    INTO v_owner_role_id;

    IF v_owner_role_id IS NULL THEN
        SELECT id
        INTO v_owner_role_id
        FROM roles
        WHERE name = 'owner';
    END IF;

    INSERT INTO permissions (name, description)
    VALUES
        ('profile.view', 'View profile'),
        ('profile.update', 'Update profile'),

        ('skills.view', 'View skills'),
        ('skills.create', 'Create skill'),
        ('skills.update', 'Update skill'),
        ('skills.delete', 'Delete skill'),

        ('projects.view', 'View projects'),
        ('projects.create', 'Create project'),
        ('projects.update', 'Update project'),
        ('projects.delete', 'Delete project'),

        ('media.upload', 'Upload images and files'),
        ('media.delete', 'Delete images and files'),

        ('experiences.view', 'View experiences'),
        ('experiences.create', 'Create experience'),
        ('experiences.update', 'Update experience'),
        ('experiences.delete', 'Delete experience'),

        ('social_links.manage', 'Manage social links'),

        ('settings.view', 'View settings'),
        ('settings.update', 'Update settings'),

        ('users.view', 'View users'),
        ('users.update', 'Update users'),
        ('users.delete', 'Delete users'),

        ('roles.view', 'View roles'),
        ('roles.manage', 'Manage roles'),

        ('permissions.view', 'View permissions'),

        ('contact_messages.view', 'View contact messages'),
        ('contact_messages.delete', 'Delete contact messages')
    ON CONFLICT (name)
    DO UPDATE SET
        description = EXCLUDED.description;

    INSERT INTO role_permissions (role_id, permission_id)
    SELECT v_owner_role_id,permissions.id
    FROM permissions
    ON CONFLICT (role_id, permission_id)
    DO NOTHING;
END;
$$;