-- ============================================
-- Seed: Initial Roles and Permissions
-- ============================================

DO $$
DECLARE
v_owner_role_id UUID;
    v_admin_role_id UUID;
    v_editor_role_id UUID;
BEGIN
INSERT INTO roles (name, description)
VALUES ('owner', 'مالك النظام ويمتلك جميع الصلاحيات')
    ON CONFLICT (name)
    DO UPDATE SET description = EXCLUDED.description
               RETURNING id INTO v_owner_role_id;

IF v_owner_role_id IS NULL THEN
SELECT id
INTO v_owner_role_id
FROM roles
WHERE name = 'owner';
END IF;

INSERT INTO roles (name, description)
VALUES ('admin', 'مدير المحتوى والنظام')
    ON CONFLICT (name)
    DO UPDATE SET description = EXCLUDED.description
               RETURNING id INTO v_admin_role_id;

IF v_admin_role_id IS NULL THEN
SELECT id
INTO v_admin_role_id
FROM roles
WHERE name = 'admin';
END IF;

INSERT INTO roles (name, description)
VALUES ('editor', 'محرر يستطيع إدارة محتوى الموقع')
    ON CONFLICT (name)
    DO UPDATE SET description = EXCLUDED.description
               RETURNING id INTO v_editor_role_id;

IF v_editor_role_id IS NULL THEN
SELECT id
INTO v_editor_role_id
FROM roles
WHERE name = 'editor';
END IF;

INSERT INTO permissions (name, description)
VALUES
    ('profile.view', 'عرض الملف الشخصي'),
    ('profile.update', 'تعديل الملف الشخصي'),
    ('skills.view', 'عرض المهارات'),
    ('skills.create', 'إنشاء مهارة'),
    ('skills.update', 'تعديل مهارة'),
    ('skills.delete', 'حذف مهارة'),
    ('projects.view', 'عرض المشاريع'),
    ('projects.create', 'إنشاء مشروع'),
    ('projects.update', 'تعديل مشروع'),
    ('projects.delete', 'حذف مشروع'),
    ('media.upload', 'رفع الصور والملفات'),
    ('media.delete', 'حذف الصور والملفات'),
    ('experiences.view', 'عرض الخبرات'),
    ('experiences.create', 'إنشاء خبرة'),
    ('experiences.update', 'تعديل خبرة'),
    ('experiences.delete', 'حذف خبرة'),
    ('social_links.manage', 'إدارة روابط التواصل'),
    ('settings.view', 'عرض إعدادات الموقع'),
    ('settings.update', 'تعديل إعدادات الموقع'),
    ('users.view', 'عرض المستخدمين'),
    ('users.update', 'تعديل المستخدمين'),
    ('users.delete', 'حذف المستخدمين'),
    ('roles.view', 'عرض الأدوار'),
    ('roles.manage', 'إدارة الأدوار'),
    ('permissions.view', 'عرض الصلاحيات'),
    ('contact_messages.view', 'عرض رسائل التواصل'),
    ('contact_messages.delete', 'حذف رسائل التواصل')
    ON CONFLICT (name)
    DO UPDATE SET description = EXCLUDED.description;

INSERT INTO role_permissions (role_id, permission_id)
SELECT v_owner_role_id, id
FROM permissions
    ON CONFLICT (role_id, permission_id) DO NOTHING;

INSERT INTO role_permissions (role_id, permission_id)
SELECT
    v_admin_role_id,
    id
FROM permissions
WHERE name NOT IN (
                   'roles.manage',
                   'permissions.view'
    )
    ON CONFLICT (role_id, permission_id) DO NOTHING;

INSERT INTO role_permissions (role_id, permission_id)
SELECT
    v_editor_role_id,
    id
FROM permissions
WHERE name IN (
               'profile.view',
               'profile.update',
               'skills.view',
               'skills.create',
               'skills.update',
               'projects.view',
               'projects.create',
               'projects.update',
               'media.upload',
               'experiences.view',
               'experiences.create',
               'experiences.update',
               'social_links.manage',
               'settings.view'
    )
    ON CONFLICT (role_id, permission_id) DO NOTHING;
END;
$$;