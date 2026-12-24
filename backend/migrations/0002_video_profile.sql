-- How the user wants an upload prepared. Existing videos were made with the defaults.
ALTER TABLE videos ADD COLUMN quality TEXT NOT NULL DEFAULT '1080p';
ALTER TABLE videos ADD COLUMN orientation TEXT NOT NULL DEFAULT 'original';
