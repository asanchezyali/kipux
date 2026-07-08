-- Auth: email + argon2 password hash on users. Passwords for the seeded demo
-- users are set at startup (see auth::ensure_demo_passwords).

ALTER TABLE users
    ADD COLUMN email         TEXT,
    ADD COLUMN password_hash TEXT;

UPDATE users SET email = 'valentina@kipux.app' WHERE id = 'a0000000-0000-0000-0000-000000000001';
UPDATE users SET email = 'andres@kipux.app'    WHERE id = 'a0000000-0000-0000-0000-000000000002';
UPDATE users SET email = 'camila@kipux.app'    WHERE id = 'a0000000-0000-0000-0000-000000000003';

ALTER TABLE users ADD CONSTRAINT users_email_unique UNIQUE (email);
