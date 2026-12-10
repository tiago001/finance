-- The structure from before migrations existed. Databases that already have
-- these tables keep them as they are: nothing is dropped or recreated, only the
-- two views are redefined.

CREATE TABLE IF NOT EXISTS `users` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `email` varchar(100) NOT NULL,
  `password` varchar(255) NOT NULL,
  `name` varchar(100) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS `login_history` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `user_id` bigint NOT NULL,
  `date` datetime NOT NULL,
  PRIMARY KEY (`id`),
  KEY `login_history_FK` (`user_id`),
  CONSTRAINT `login_history_FK` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS `settings` (
  `my_row_id` bigint unsigned NOT NULL AUTO_INCREMENT INVISIBLE,
  `user_id` bigint NOT NULL,
  `budget` double DEFAULT NULL,
  PRIMARY KEY (`my_row_id`),
  KEY `settings_FK` (`user_id`),
  CONSTRAINT `settings_FK` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- category_type is 'expenses' or 'incomes'
CREATE TABLE IF NOT EXISTS `categories` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `user_id` bigint NOT NULL,
  `category` varchar(100) NOT NULL,
  `category_type` varchar(100) NOT NULL,
  `created_date` datetime NOT NULL,
  `budget` double DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `category_expenses_users_FK` (`user_id`),
  CONSTRAINT `category_expenses_users_FK` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS `expenses` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `name` varchar(255) NOT NULL,
  `value` double NOT NULL,
  `category` varchar(255) NOT NULL DEFAULT 'Indefinido',
  `date` date NOT NULL,
  `user_id` bigint NOT NULL,
  `created_date` datetime DEFAULT NULL,
  `category_id` bigint DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `expenses_FK` (`user_id`),
  KEY `expenses_categories_FK` (`category_id`),
  CONSTRAINT `expenses_categories_FK` FOREIGN KEY (`category_id`) REFERENCES `categories` (`id`),
  CONSTRAINT `expenses_FK` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS `incomes` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `obs` varchar(255) DEFAULT NULL,
  `value` double NOT NULL,
  `date` date NOT NULL,
  `created_date` datetime NOT NULL,
  `user_id` bigint NOT NULL,
  `category_id` bigint DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `incomes_FK` (`user_id`),
  KEY `incomes_categories_FK` (`category_id`),
  CONSTRAINT `incomes_categories_FK` FOREIGN KEY (`category_id`) REFERENCES `categories` (`id`),
  CONSTRAINT `incomes_FK` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

-- Filled by the daily job in src/jobs/stock_update.rs
CREATE TABLE IF NOT EXISTS `stocks` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `stock` varchar(10) NOT NULL,
  `name` varchar(50) NOT NULL,
  `close` decimal(10,2) NOT NULL,
  `change` decimal(10,2) DEFAULT NULL,
  `volume` bigint NOT NULL,
  `market_cap` decimal(18,4) DEFAULT NULL,
  `logo` varchar(250) NOT NULL,
  `sector` varchar(50) DEFAULT NULL,
  `type` varchar(50) NOT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE IF NOT EXISTS `investments` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `stock` varchar(100) NOT NULL,
  `name` varchar(100) DEFAULT NULL,
  `quantity` bigint NOT NULL,
  `user_id` bigint NOT NULL,
  PRIMARY KEY (`id`),
  KEY `investments_users_FK` (`user_id`),
  CONSTRAINT `investments_users_FK` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE OR REPLACE VIEW `expenses_view` AS
SELECT
  `e`.`id` AS `id`,
  `e`.`name` AS `name`,
  `e`.`value` AS `value`,
  `e`.`date` AS `date`,
  `e`.`user_id` AS `user_id`,
  `e`.`created_date` AS `created_date`,
  IF(`c`.`category` IS NOT NULL, `c`.`category`, '') AS `category`,
  `e`.`category_id` AS `category_id`
FROM `expenses` `e`
LEFT JOIN `categories` `c` ON `e`.`category_id` = `c`.`id`;

CREATE OR REPLACE VIEW `incomes_view` AS
SELECT
  `i`.`id` AS `id`,
  `i`.`obs` AS `obs`,
  `i`.`value` AS `value`,
  `i`.`date` AS `date`,
  `i`.`created_date` AS `created_date`,
  `i`.`user_id` AS `user_id`,
  IF(`c`.`category` IS NOT NULL, `c`.`category`, '') AS `category`,
  `i`.`category_id` AS `category_id`
FROM `incomes` `i`
LEFT JOIN `categories` `c` ON `i`.`category_id` = `c`.`id`;
