//! Estado global compartido entre pantallas.
//!
//! Se crea una sola vez en `main.rs` con `EstadoApp::nuevo()` y se entrega con `provide_context`.
//! Cualquier pagina lo lee con `EstadoApp::usar()`. Todos los campos son signals, asi que el
//! struct es `Copy` y se puede mover dentro de closures sin clonar.

use leptos::prelude::*;
use memoria::corpus::andina;
use memoria::model::{Corpus, Fuente, ReglaCompartir};
use memoria::permisos::reglas_propuestas;

/// Una respuesta de Sofia en la entrevista: numero de pregunta (1 a 5) y su texto.
#[derive(Clone, Debug, PartialEq)]
pub struct RespuestaEntrevista {
    pub pregunta: u8,
    pub texto: String,
}

#[derive(Clone, Copy)]
pub struct EstadoApp {
    /// Datos ficticios de Andina (solo lectura).
    pub corpus: StoredValue<Corpus>,
    /// Reglas de permisos entre areas; /permisos las aprueba o rechaza, /descuento las lee.
    pub reglas: RwSignal<Vec<ReglaCompartir>>,
    /// Respuestas dadas en /entrevista, en orden.
    pub respuestas: RwSignal<Vec<RespuestaEntrevista>>,
    /// Fuentes conectadas en la entrevista; alimentan `mapa_parcial`.
    pub fuentes_conectadas: RwSignal<Vec<Fuente>>,
    /// Ids de acciones que Sofia aprobo (`Accion.id`).
    pub acciones_aprobadas: RwSignal<Vec<String>>,
    /// Ids de acciones descartadas.
    pub acciones_descartadas: RwSignal<Vec<String>>,
}

impl EstadoApp {
    pub fn nuevo() -> Self {
        Self {
            corpus: StoredValue::new(andina()),
            reglas: RwSignal::new(reglas_propuestas()),
            respuestas: RwSignal::new(Vec::new()),
            fuentes_conectadas: RwSignal::new(Vec::new()),
            acciones_aprobadas: RwSignal::new(Vec::new()),
            acciones_descartadas: RwSignal::new(Vec::new()),
        }
    }

    /// Lee el estado desde el contexto. Panica si `main.rs` no lo entrego.
    pub fn usar() -> Self {
        expect_context::<Self>()
    }
}
