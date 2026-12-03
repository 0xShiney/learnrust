-- Skema contoh untuk fase 13 dan proyek 09/10.
-- Muat dengan: docker compose exec -T db psql -U lab -d lab < sql/schema.sql
-- Bersifat idempoten: aman dijalankan berulang.

CREATE TABLE IF NOT EXISTS pengguna (
    id          BIGSERIAL PRIMARY KEY,
    nama        TEXT        NOT NULL CHECK (length(trim(nama)) > 0),
    email       TEXT        NOT NULL UNIQUE,
    dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS tugas (
    id           BIGSERIAL PRIMARY KEY,
    pengguna_id  BIGINT      NOT NULL REFERENCES pengguna(id) ON DELETE CASCADE,
    judul        TEXT        NOT NULL CHECK (length(trim(judul)) > 0),
    selesai      BOOLEAN     NOT NULL DEFAULT false,
    dibuat_pada  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_tugas_pengguna ON tugas(pengguna_id);

-- Seed data (dilewati bila email sudah ada).
INSERT INTO pengguna (nama, email)
VALUES ('Ana', 'ana@example.com'),
       ('Budi', 'budi@example.com')
ON CONFLICT (email) DO NOTHING;

INSERT INTO tugas (pengguna_id, judul, selesai)
SELECT p.id, t.judul, t.selesai
FROM pengguna p
JOIN (VALUES ('belajar ownership', false),
             ('belajar async', true)) AS t(judul, selesai) ON true
WHERE p.email = 'ana@example.com'
  AND NOT EXISTS (
      SELECT 1 FROM tugas x WHERE x.pengguna_id = p.id AND x.judul = t.judul
  );
