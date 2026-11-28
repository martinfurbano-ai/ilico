//! Respuestas, hallazgos, casos de uso y mapa. Todas las funciones son puras.

use crate::fecha::Fecha;
use crate::model::{
    Accion, Brief, ClienteFrio, Corpus, DecisionDescuento, Fuente, Hallazgo, Mapa, ReglaCompartir,
    Respuesta,
};

// STUB: lo implementa A1/A2/A3
pub fn hallazgos_primer_dia(_c: &Corpus, _hoy: Fecha) -> Vec<Hallazgo> {
    Vec::new()
}

// STUB: lo implementa A1/A2/A3
pub fn clientes_enfriandose(_c: &Corpus, _hoy: Fecha, _dias_minimos: i64) -> Vec<ClienteFrio> {
    Vec::new()
}

// STUB: lo implementa A1/A2/A3
pub fn preparar_visita(_c: &Corpus, _cliente_id: &str, _hoy: Fecha) -> Option<Brief> {
    None
}

// STUB: lo implementa A1/A2/A3
pub fn evaluar_descuento(
    _c: &Corpus,
    _cliente_id: &str,
    _pct: u8,
    _hoy: Fecha,
    _reglas: &[ReglaCompartir],
) -> Option<DecisionDescuento> {
    None
}

// STUB: lo implementa A1/A2/A3
pub fn preguntar(_c: &Corpus, texto: &str, _hoy: Fecha) -> Respuesta {
    Respuesta {
        pregunta: texto.to_string(),
        titulo: String::new(),
        cuerpo: String::new(),
        items: Vec::new(),
        fuentes: Vec::new(),
        acciones: Vec::new(),
        sabe: false,
        derivar_a: None,
    }
}

// STUB: lo implementa A1/A2/A3
pub fn preguntas_sugeridas() -> Vec<String> {
    Vec::new()
}

// STUB: lo implementa A1/A2/A3
pub fn mapa(_c: &Corpus) -> Mapa {
    Mapa {
        nodos: Vec::new(),
        hilos: Vec::new(),
        conteos: Vec::new(),
        donde_vive: Vec::new(),
    }
}

// STUB: lo implementa A1/A2/A3
pub fn mapa_parcial(_c: &Corpus, _fuentes_conectadas: &[Fuente]) -> Mapa {
    Mapa {
        nodos: Vec::new(),
        hilos: Vec::new(),
        conteos: Vec::new(),
        donde_vive: Vec::new(),
    }
}

// STUB: lo implementa A2. Lo que espera el sí de Sofía en su Home (borradores de Truffle y pedidos entre áreas).
pub fn bandeja(_c: &Corpus, _hoy: Fecha) -> Vec<Accion> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::andina;
    use crate::fecha::HOY;

    #[test]
    fn el_stub_no_sabe_nada() {
        let r = preguntar(&andina(), "hola", HOY);
        assert!(!r.sabe);
        assert_eq!(r.pregunta, "hola");
    }
}
