//! Datos ficticios de Andina Alimentos.

use crate::model::Corpus;

// STUB: lo implementa A1/A2/A3
pub fn andina() -> Corpus {
    Corpus {
        empresa: "Andina Alimentos".to_string(),
        personas: Vec::new(),
        clientes: Vec::new(),
        registros: Vec::new(),
        facturas: Vec::new(),
        pedidos: Vec::new(),
        decisiones: Vec::new(),
        documentos: Vec::new(),
    }
}
