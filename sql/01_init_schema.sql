-- ============================================================
-- Onduleo — Database init script
-- Schema: ondu
-- Target: Azure SQL Database (sql-nova-p-data / db-nova-p-data)
-- ============================================================

IF NOT EXISTS (SELECT * FROM sys.schemas WHERE name = 'ondu')
BEGIN
    EXEC('CREATE SCHEMA ondu');
END
GO

IF OBJECT_ID('ondu.exercices', 'U') IS NOT NULL
    DROP TABLE ondu.exercices;
GO

CREATE TABLE ondu.exercices (
    code                    VARCHAR(10)   NOT NULL PRIMARY KEY,
    nom                     NVARCHAR(255) NOT NULL,
    discipline              VARCHAR(20)   NOT NULL,  -- crawl | dos | brasse | papillon | quatreNages
    categorie               VARCHAR(20)   NOT NULL,  -- technique | endurance | vitesse | recuperation | echaufement
    niveau                  VARCHAR(20)   NOT NULL,  -- debutant | intermediaire | avance | expert
    objectif                NVARCHAR(1000) NOT NULL,
    description             NVARCHAR(MAX)  NOT NULL,
    bipalme                 BIT           NULL,
    monopalme               BIT           NULL,
    planche                 BIT           NULL,
    tuba                    BIT           NULL,
    chronometre             BIT           NULL,
    consigne_cle            NVARCHAR(500) NOT NULL,
    indicateur_succes      NVARCHAR(500) NOT NULL,
    erreur_typique_corrigee NVARCHAR(500) NOT NULL,
    ressources              NVARCHAR(MAX) NULL      -- JSON array of strings, e.g. '["url1","url2"]'
);
GO

-- Index for potential filtering by discipline / categorie / niveau
CREATE INDEX IX_exercices_discipline ON ondu.exercices(discipline);
CREATE INDEX IX_exercices_categorie  ON ondu.exercices(categorie);
CREATE INDEX IX_exercices_niveau     ON ondu.exercices(niveau);
GO
