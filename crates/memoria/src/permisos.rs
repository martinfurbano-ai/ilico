//! Reglas de que comparte cada area con las demas.

use crate::model::{Area, Auditoria, Nivel, ReglaCompartir};

// STUB: lo implementa A1/A2/A3
pub fn reglas_propuestas() -> Vec<ReglaCompartir> {
    Vec::new()
}

// STUB: lo implementa A1/A2/A3
pub fn aprobar(reglas: &[ReglaCompartir], _id: &str) -> Vec<ReglaCompartir> {
    reglas.to_vec()
}

// STUB: lo implementa A1/A2/A3
pub fn rechazar(reglas: &[ReglaCompartir], _id: &str) -> Vec<ReglaCompartir> {
    reglas.to_vec()
}

// STUB: lo implementa A1/A2/A3
pub fn nivel_para(_reglas: &[ReglaCompartir], _de: Area, _a: Area, _dato: &str) -> Nivel {
    Nivel::Nunca
}

// STUB: lo implementa A3. Registro de Amanita: lo que leyó cada honguito y con qué permiso, según las reglas vigentes.
pub fn registro_auditoria(_reglas: &[ReglaCompartir]) -> Vec<Auditoria> {
    Vec::new()
}
