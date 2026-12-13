use crate::sessions::models::{BlocExercice, BlocSession, PhaseSeance, Session};

pub fn mock_sessions() -> Vec<Session> {
    vec![
        Session {
            id: "S001".to_string(),
            date: "2025-06-02T09:00:00Z".to_string(),
            duree_min: 60,
            objectif: "Améliorer l'endurance en nage libre".to_string(),
            poll_size: 12,
            rpe_cible: 6,
            blocs: vec![
                BlocSession {
                    phase: PhaseSeance::Echauffement,
                    comment: Some("Activation douce".to_string()),
                    repetitions: 1,
                    exercice: vec![
                        BlocExercice {
                            exercice_id: "E001".to_string(),
                            repetitions: 200,
                        },
                    ],
                    bipalme: Some(true),
                    monopalme: None,
                    planche: None,
                    tuba: Some(true),
                },
                BlocSession {
                    phase: PhaseSeance::Technique,
                    comment: None,
                    repetitions: 4,
                    exercice: vec![
                        BlocExercice {
                            exercice_id: "E002".to_string(),
                            repetitions: 50,
                        },
                    ],
                    bipalme: None,
                    monopalme: None,
                    planche: Some(true),
                    tuba: None,
                },
                BlocSession {
                    phase: PhaseSeance::Physique,
                    comment: Some("Série principale".to_string()),
                    repetitions: 8,
                    exercice: vec![
                        BlocExercice {
                            exercice_id: "E001".to_string(),
                            repetitions: 100,
                        },
                    ],
                    bipalme: Some(true),
                    monopalme: Some(false),
                    planche: None,
                    tuba: None,
                },
                BlocSession {
                    phase: PhaseSeance::RetourAuCalme,
                    comment: None,
                    repetitions: 1,
                    exercice: vec![
                        BlocExercice {
                            exercice_id: "E003".to_string(),
                            repetitions: 200,
                        },
                    ],
                    bipalme: None,
                    monopalme: None,
                    planche: None,
                    tuba: None,
                },
            ],
            rpe_reel: Some(7),
            notes: Some("Bonne sensation générale, respiration maîtrisée".to_string()),
        },
        Session {
            id: "S002".to_string(),
            date: "2025-06-04T18:30:00Z".to_string(),
            duree_min: 45,
            objectif: "Travailler la technique de la brasse".to_string(),
            poll_size: 10,
            rpe_cible: 5,
            blocs: vec![
                BlocSession {
                    phase: PhaseSeance::Echauffement,
                    comment: None,
                    repetitions: 1,
                    exercice: vec![
                        BlocExercice {
                            exercice_id: "E004".to_string(),
                            repetitions: 300,
                        },
                    ],
                    bipalme: None,
                    monopalme: None,
                    planche: None,
                    tuba: Some(true),
                },
                BlocSession {
                    phase: PhaseSeance::Technique,
                    comment: Some("Focus coordination bras/jambes".to_string()),
                    repetitions: 6,
                    exercice: vec![
                        BlocExercice {
                            exercice_id: "E005".to_string(),
                            repetitions: 25,
                        },
                    ],
                    bipalme: None,
                    monopalme: Some(true),
                    planche: None,
                    tuba: None,
                },
            ],
            rpe_reel: None,
            notes: None,
        },
    ]
}
