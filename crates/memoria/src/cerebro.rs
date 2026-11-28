//! Archivos markdown que deja el onboarding, con el formato que el AI Brain Starter ya lee.
//! STUB: lo implementa A4 (ver docs/CONTRATOS.md).

use crate::fecha::Fecha;
use crate::model::{ArchivoCerebro, Corpus, Fuente, ReglaCompartir};

/// respuestas: (número de pregunta 1 a 5, texto) de la entrevista.
pub fn archivos_onboarding(
    _c: &Corpus,
    _respuestas: &[(u8, String)],
    _fuentes: &[Fuente],
    _reglas: &[ReglaCompartir],
    _hoy: Fecha,
) -> Vec<ArchivoCerebro> {
    Vec::new()
}
