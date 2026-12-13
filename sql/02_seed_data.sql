-- ============================================================
-- Onduleo — Mock / seed data
-- Run AFTER 01_init_schema.sql
-- ============================================================

DELETE FROM ondu.exercices;
GO

INSERT INTO ondu.exercices
    (code, nom, discipline, categorie, niveau, objectif, description,
     bipalme, monopalme, planche, tuba, chronometre,
     consigne_cle, indicateur_succes, erreur_typique_corrigee, ressources)
VALUES
-- ── Crawl ──────────────────────────────────────────────────
('CR-001', N'Crawl 6 temps', 'crawl', 'technique', 'debutant',
 N'Améliorer la rotation du corps et la coordination bras/jambes',
 N'Nage en crawl en décomposant le mouvement en 6 temps : entrée de la main, traction, poussée, sortie, retour aérien, battement.',
 0, NULL, NULL, NULL, 1,
 N'Pense à rouler les épaules, pas les hanches',
 N'Rotation visible à 45° des deux côtés, 6 temps bien marqués',
 N'Crawl trop plat, manque de rotation du buste',
 N'["https://www.ffessm.fr/exercice-crawl-6-temps"]'),

('CR-002', N'Crawl catch-up', 'crawl', 'technique', 'debutant',
 N'Allonger la phase de traction et améliorer l''amplitude du geste',
 N'Le nageur attend que la main ait rattrapé l''autre devant avant de commencer la traction suivante.',
 NULL, NULL, NULL, NULL, NULL,
 N'Touche la main opposée devant avant de tirer',
 N'La main touche l''autre avant chaque nouvelle traction',
 N'Traction trop précoce, nage en ''moulinette''',
 NULL),

('CR-003', N'Crawl 50m sprint', 'crawl', 'vitesse', 'avance',
 N'Développer la vitesse maximale en crawl sur courte distance',
 N'Série de 50m à vitesse maximale avec récupération complète entre chaque',
 NULL, NULL, NULL, NULL, 1,
 N'Fréquence maximale, amplitude conservée',
 N'50m en moins de 35 secondes (niveau national)',
 N'Fréquence qui monte mais amplitude qui s''effondre',
 NULL),

('CR-004', N'Crawl endurance 1000m continu', 'crawl', 'endurance', 'intermediaire',
 N'Maintenir une allure régulière sur longue distance',
 N'1000m en continu à allure constante, fréquence cardiaque cible 140-150 bpm',
 NULL, NULL, NULL, NULL, 1,
 N'Allure régulière, ne pas partir trop vite',
 N'1000m en 18-20 minutes avec allure stable',
 N'Départ trop rapide, fin de parcours difficile',
 NULL),

('CR-005', N'Crawl avec pull-buoy', 'crawl', 'technique', 'debutant',
 N'Se concentrer sur le geste des bras sans se soucier des jambes',
 N'Crawl avec pull-buoy entre les cuisses pour isoler le travail des bras',
 NULL, NULL, NULL, NULL, NULL,
 N'Hanches hautes, regard vers le fond, traction longue',
 N'Sensation de glisse, traction efficace sans battement',
 N'Jambes qui coulent malgré le pull-buoy, buste qui s''affaisse',
 NULL),

-- ── Dos ────────────────────────────────────────────────────
('DO-001', N'Dos rotation d''épaules', 'dos', 'technique', 'debutant',
 N'Améliorer la rotation du corps en dos crawlé',
 N'Exercice de dos focalisé sur la rotation des épaules et des hanches, un bras en l''air à la verticale',
 NULL, NULL, NULL, NULL, NULL,
 N'L''épaule sort de l''eau à chaque rotation, le petit doigt entre le premier',
 N'Rotation de 45° visible, entrée par le petit doigt',
 N'Dos plat sans rotation, entrée de la main par le pouce',
 NULL),

('DO-002', N'Dos sprint 25m', 'dos', 'vitesse', 'expert',
 N'Vitesse maximale en dos sur très courte distance',
 N'Série de 25m dos à vitesse maximale, départ plongé si possible',
 NULL, NULL, NULL, NULL, 1,
 N'Explosion au départ, fréquence maximale, virages explosifs',
 N'25m en moins de 15 secondes',
 N'Départ mou, perte de vitesse aux virages',
 NULL),

-- ── Brasse ─────────────────────────────────────────────────
('BR-001', N'Brasse coulée allongée', 'brasse', 'technique', 'intermediaire',
 N'Maximiser la phase de glisse après chaque mouvement',
 N'Travail de la coulée en brasse : après le mouvement de jambes, rester allongé le plus longtemps possible',
 NULL, NULL, 1, NULL, NULL,
 N'Tends les bras devant, serre les fesses, glisse avant de respirer',
 N'Glisse de 2 mètres minimum après chaque cycle',
 N'Retour des bras trop tôt, pas de glisse du tout',
 N'["https://www.ffessm.fr/exercice-brasse-coulee"]'),

('BR-002', N'Brasse 2 coups 1 respiration', 'brasse', 'technique', 'debutant',
 N'Coordonner la respiration avec le cycle de nage',
 N'Nager en brasse en ne faisant que 2 mouvements de bras pour 1 respiration',
 NULL, NULL, NULL, NULL, NULL,
 N'Expire dans l''eau, inspire en sortant la tête, remets la tête vite',
 N'Respiration fluide sans casser la glisse',
 N'Tête qui reste trop longtemps sortie, jambes qui s''écartent',
 NULL),

('BR-003', N'Brasse endurance 800m', 'brasse', 'endurance', 'intermediaire',
 N'Tenir 800m en brasse à allure régulière',
 N'800m continu en brasse, allure conversationnelle, travail de l''endurance spécifique',
 NULL, NULL, NULL, NULL, 1,
 N'Cycle long, glisse maximale, respiration tous les 2 ou 3 cycles',
 N'800m en 16-18 minutes sans s''arrêter',
 N'Cycle qui se raccourcit avec la fatigue',
 NULL),

-- ── Papillon ────────────────────────────────────────────────
('PA-001', N'Papillon dauphin (ondulation)', 'papillon', 'technique', 'avance',
 N'Maîtriser l''ondulation du corps, base de tout le papillon',
 N'Nager en ondulation pure, bras le long du corps ou devant, travail du mouvement de dauphin',
 NULL, NULL, NULL, 1, NULL,
 N'Le mouvement part des épaules, descend jusqu''aux pieds, retour souple',
 N'Ondulation fluide de la tête aux pieds, déplacement efficace',
 N'Ondulation qui part des genoux, pas de propulsion',
 N'["https://www.ffessm.fr/ondulation-papillon"]'),

('PA-002', N'Papillon 1 bras', 'papillon', 'technique', 'expert',
 N'Isoler et corriger le geste d''un bras en papillon',
 N'Nager le papillon avec un seul bras, l''autre le long du corps. Alterner les côtés',
 NULL, NULL, NULL, NULL, NULL,
 N'Garde le bras le long du corps, ne le laisse pas tomber',
 N'Geste symétrique, même amplitude des deux côtés',
 N'Asymétrie de geste, un bras plus faible que l''autre',
 NULL),

('PA-003', N'Papillon sprint 50m', 'papillon', 'vitesse', 'expert',
 N'Vitesse maximale en papillon',
 N'50m papillon à vitesse maximale, travail de la fréquence et de l''amplitude',
 1, NULL, NULL, NULL, 1,
 N'Respiration tous les 2 mouvements, fréquence élevée',
 N'50m en moins de 28 secondes',
 N'Fréquence excessive au détriment de l''amplitude',
 NULL),

-- ── Quatre nages ───────────────────────────────────────────
('QN-001', N'4 nages 100m enchaînés', 'quatreNages', 'endurance', 'intermediaire',
 N'Enchaîner les 4 nages avec des transitions efficaces',
 N'100m de chaque nage (papillon, dos, brasse, crawl) en continu, virages et transitions travaillés',
 NULL, NULL, NULL, NULL, 1,
 N'Garde de l''énergie pour le crawl final, transitions rapides',
 N'400m total en moins de 7 minutes',
 N'Trop dépenser en papillon, crawl final au ralenti',
 NULL),

('QN-002', N'4 nages éducensed — 25m de chaque', 'quatreNages', 'technique', 'debutant',
 N'Découvrir ou réviser les 4 nages avec des distances courtes',
 N'25m de chaque nage avec 30s de repos entre chaque. Focus sur la technique de chaque nage',
 NULL, NULL, 1, NULL, NULL,
 N'Technique avant vitesse, pense à chaque consigne de nage',
 N'4 nages nagées sans s''arrêter, technique correcte',
 N'Technique dégradée quand on veut aller vite',
 NULL),

-- ── Échauffement / Récupération ────────────────────────────
('EC-001', N'Échauffement 400m varié', 'quatreNages', 'echaufement', 'debutant',
 N'Échauffer le corps progressivement avant la séance principale',
 N'400m en nage libre, 100m de chaque nage ou nage au choix, allure très facile',
 NULL, NULL, 1, 1, NULL,
 N'Nage souple, respire calmement, détends-toi',
 N'Sensation de chaleur musculaire, respiration calme',
 N'Partir trop vite, brûler des étapes',
 NULL),

('RE-001', N'Récupération active 200m dos souple', 'dos', 'recuperation', 'debutant',
 N'Récupérer activement en fin de séance pour éliminer les lactates',
 N'200m en dos crawlé très souple, allure de récupération, respiration profonde',
 NULL, NULL, NULL, NULL, NULL,
 N'Dos très relâché, grande amplitude, respiration abdominale',
 N'Fréquence cardiaque qui redescend, sensation de décontraction',
 N'Récupération trop intense qui ne récupère pas',
 NULL);
GO

SELECT COUNT(*) AS total_exercices FROM ondu.exercices;
GO
