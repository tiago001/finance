-- Lets a category be disabled instead of deleted. Existing ones stay active.
ALTER TABLE `categories`
  ADD COLUMN `active` tinyint(1) NOT NULL DEFAULT 1;
