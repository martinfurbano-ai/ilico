//! Formato de texto que comparten el motor y las pantallas.

/// "8 %", con espacio duro (U+00A0) para que el número y el signo nunca queden en líneas distintas.
pub fn pct_texto(pct: impl std::fmt::Display) -> String {
    format!("{pct}\u{a0}%")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_porcentaje_lleva_espacio_duro() {
        assert_eq!(pct_texto(8), "8\u{a0}%");
        assert_eq!(pct_texto(15u64), "15\u{a0}%");
        assert_ne!(pct_texto(5), "5 %", "no es un espacio normal");
    }
}
