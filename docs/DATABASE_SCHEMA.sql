-- Qouffa Aid — Official SQLite Schema (Single Source of Truth)
-- No inventory, stock, recipes, or donor tables.

PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;

CREATE TABLE IF NOT EXISTS settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  org_name TEXT NOT NULL DEFAULT 'جمعية البركة للتضامن والعمل الخيري',
  license_number TEXT DEFAULT '',
  wilaya TEXT DEFAULT '',
  phone TEXT DEFAULT '',
  email TEXT DEFAULT '',
  address TEXT DEFAULT '',
  logo_filename TEXT DEFAULT '',
  active_season_id TEXT,
  updated_at TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS seasons (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL UNIQUE,
  year INTEGER NOT NULL,
  created_at TEXT DEFAULT (date('now'))
);

CREATE TABLE IF NOT EXISTS social_cases (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL UNIQUE,
  points INTEGER NOT NULL DEFAULT 10,
  color TEXT NOT NULL DEFAULT 'emerald',
  sort_order INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS families (
  id TEXT PRIMARY KEY,
  season_id TEXT NOT NULL,
  serial INTEGER NOT NULL,
  full_name TEXT NOT NULL,
  nid TEXT DEFAULT '',
  phone TEXT DEFAULT '',
  neighborhood TEXT NOT NULL DEFAULT 'غير محدد',
  members_count INTEGER NOT NULL DEFAULT 1 CHECK (members_count >= 1),
  monthly_income INTEGER NOT NULL DEFAULT 0 CHECK (monthly_income >= 0),
  distribution_status TEXT NOT NULL DEFAULT 'pending'
    CHECK (distribution_status IN ('pending', 'delivered', 'postponed', 'rejected')),
  delivered_at TEXT DEFAULT '',
  delivered_to TEXT DEFAULT '',
  notes TEXT DEFAULT '',
  avatar_filename TEXT DEFAULT '',
  created_at TEXT DEFAULT (datetime('now')),
  updated_at TEXT DEFAULT (datetime('now')),
  FOREIGN KEY (season_id) REFERENCES seasons(id) ON DELETE CASCADE,
  UNIQUE (season_id, serial)
);

CREATE TABLE IF NOT EXISTS family_cases (
  family_id TEXT NOT NULL,
  case_id TEXT NOT NULL,
  PRIMARY KEY (family_id, case_id),
  FOREIGN KEY (family_id) REFERENCES families(id) ON DELETE CASCADE,
  FOREIGN KEY (case_id) REFERENCES social_cases(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_families_season ON families(season_id);
CREATE INDEX IF NOT EXISTS idx_families_status ON families(season_id, distribution_status);
CREATE INDEX IF NOT EXISTS idx_families_nid ON families(season_id, nid);
CREATE INDEX IF NOT EXISTS idx_families_neighborhood ON families(season_id, neighborhood);

-- Default seed row for settings
INSERT OR IGNORE INTO settings (id, org_name) VALUES (1, 'جمعية البركة للتضامن والعمل الخيري');

-- Default social cases seed
INSERT OR IGNORE INTO social_cases (id, name, points, color, sort_order) VALUES
  ('widow', 'أرملة', 30, 'purple', 1),
  ('orphan', 'كفالة أيتام', 25, 'indigo', 2),
  ('disability', 'إعاقة / ذوو احتياجات خاصة', 25, 'rose', 3),
  ('chronic', 'مرض مزمن', 20, 'amber', 4),
  ('unemployed', 'عاطل عن العمل / بدون دخل', 20, 'orange', 5),
  ('elderly', 'كبير سن (وحيد)', 15, 'teal', 6),
  ('divorced', 'مطلقة معولة', 20, 'pink', 7),
  ('large_family', 'أسرة كثيرة العدد (6+)', 15, 'emerald', 8);
