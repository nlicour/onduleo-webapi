use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use super::models::{Categorie, Discipline, Exercice, ExerciceCreate, ExerciceUpdate, Niveau};
use super::ExerciceAppState;

/// GET /exercices — list all exercices from the database
pub async fn list_exercices(
    State(state): State<ExerciceAppState>,
) -> Result<Json<Vec<Exercice>>, StatusCode> {
    let mut client = state
        .db
        .connect()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let stream = client
        .query(
            "SELECT code, nom, discipline, categorie, niveau, objectif, description, \
             bipalme, monopalme, planche, tuba, chronometre, \
             consigne_cle, indicateur_succes, erreur_typique_corrigee, ressources \
             FROM ondu.exercices",
            &[],
        )
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rows = stream
        .into_first_result()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let exercices = rows
        .iter()
        .map(row_to_exercice)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(exercices))
}

/// GET /exercices/:code — fetch a single exercice from the database
pub async fn get_exercice(
    State(state): State<ExerciceAppState>,
    Path(code): Path<String>,
) -> Result<Json<Exercice>, StatusCode> {
    let mut client = state
        .db
        .connect()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let stream = client
        .query(
            "SELECT code, nom, discipline, categorie, niveau, objectif, description, \
             bipalme, monopalme, planche, tuba, chronometre, \
             consigne_cle, indicateur_succes, erreur_typique_corrigee, ressources \
             FROM ondu.exercices WHERE code = @P1",
            &[&code],
        )
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let row = stream
        .into_first_result()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .next()
        .ok_or(StatusCode::NOT_FOUND)?;

    let exercice = row_to_exercice(&row).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(exercice))
}

/// POST /exercices — create a new exercice (in-memory store)
pub async fn create_exercice(
    State(state): State<ExerciceAppState>,
    Json(payload): Json<ExerciceCreate>,
) -> Result<(StatusCode, Json<Exercice>), (StatusCode, Json<serde_json::Value>)> {
    match state.store.create(payload) {
        Ok(exercice) => Ok((StatusCode::CREATED, Json(exercice))),
        Err(msg) => Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": msg })),
        )),
    }
}

/// PUT /exercices/:code — update an existing exercice (in-memory store)
pub async fn update_exercice(
    State(state): State<ExerciceAppState>,
    Path(code): Path<String>,
    Json(payload): Json<ExerciceUpdate>,
) -> Result<Json<Exercice>, StatusCode> {
    state
        .store
        .update(&code, payload)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

/// DELETE /exercices/:code — delete an exercice (in-memory store)
pub async fn delete_exercice(
    State(state): State<ExerciceAppState>,
    Path(code): Path<String>,
) -> StatusCode {
    if state.store.delete(&code).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

/// Map a tiberius row to an Exercice struct.
fn row_to_exercice(
    row: &tiberius::Row,
) -> Result<Exercice, Box<dyn std::error::Error + Send + Sync>> {
    let get_str = |idx: usize| -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        row.try_get::<&str, _>(idx)?
            .map(|s| s.to_string())
            .ok_or_else(|| format!("missing column {idx}").into())
    };

    let code = get_str(0)?;
    let nom = get_str(1)?;
    let discipline_str = get_str(2)?;
    let categorie_str = get_str(3)?;
    let niveau_str = get_str(4)?;
    let objectif = get_str(5)?;
    let description = get_str(6)?;
    let bipalme: Option<bool> = row.try_get(7)?;
    let monopalme: Option<bool> = row.try_get(8)?;
    let planche: Option<bool> = row.try_get(9)?;
    let tuba: Option<bool> = row.try_get(10)?;
    let chronometre: Option<bool> = row.try_get(11)?;
    let consigne_cle = get_str(12)?;
    let indicateur_succes = get_str(13)?;
    let erreur_typique_corrigee = get_str(14)?;
    let ressources: Option<Vec<String>> = match row.try_get::<&str, _>(15)? {
        Some(json) => Some(serde_json::from_str(json)?),
        None => None,
    };

    Ok(Exercice {
        code,
        nom,
        discipline: parse_discipline(&discipline_str)?,
        categorie: parse_categorie(&categorie_str)?,
        niveau: parse_niveau(&niveau_str)?,
        objectif,
        description,
        bipalme,
        monopalme,
        planche,
        tuba,
        chronometre,
        consigne_cle,
        indicateur_succes,
        erreur_typique_corrigee,
        ressources,
    })
}

fn parse_discipline(s: &str) -> Result<Discipline, Box<dyn std::error::Error + Send + Sync>> {
    match s {
        "crawl" => Ok(Discipline::Crawl),
        "dos" => Ok(Discipline::Dos),
        "brasse" => Ok(Discipline::Brasse),
        "papillon" => Ok(Discipline::Papillon),
        "quatreNages" => Ok(Discipline::QuatreNages),
        other => Err(format!("unknown discipline: {other}").into()),
    }
}

fn parse_categorie(s: &str) -> Result<Categorie, Box<dyn std::error::Error + Send + Sync>> {
    match s {
        "technique" => Ok(Categorie::Technique),
        "endurance" => Ok(Categorie::Endurance),
        "vitesse" => Ok(Categorie::Vitesse),
        "recuperation" => Ok(Categorie::Recuperation),
        "echaufement" => Ok(Categorie::Echaufement),
        other => Err(format!("unknown categorie: {other}").into()),
    }
}

fn parse_niveau(s: &str) -> Result<Niveau, Box<dyn std::error::Error + Send + Sync>> {
    match s {
        "debutant" => Ok(Niveau::Debutant),
        "intermediaire" => Ok(Niveau::Intermediaire),
        "avance" => Ok(Niveau::Avance),
        "expert" => Ok(Niveau::Expert),
        other => Err(format!("unknown niveau: {other}").into()),
    }
}
