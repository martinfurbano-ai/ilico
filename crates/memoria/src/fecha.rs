//! Fechas simples (calendario gregoriano) sin dependencias.

/// Dia calendario. Los campos son publicos; usa `Fecha::new` para construirla.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fecha {
    pub anio: u16,
    pub mes: u8,
    pub dia: u8,
}

/// "Hoy" del demo: lunes 23 de noviembre de 2026.
pub const HOY: Fecha = Fecha::new(2026, 11, 23);

const DIAS_SEMANA: [&str; 7] = [
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
    "domingo",
];

const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

const MESES_CORTOS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

impl Fecha {
    pub const fn new(anio: u16, mes: u8, dia: u8) -> Self {
        Self { anio, mes, dia }
    }

    /// Dias desde el 1970-01-01 (algoritmo civil de Howard Hinnant).
    fn dias_civiles(&self) -> i64 {
        let mes = i64::from(self.mes);
        let anio = i64::from(self.anio) - i64::from(mes <= 2);
        let era = anio.div_euclid(400);
        let yoe = anio - era * 400;
        let mp = (mes + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.dia) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Dias que faltan para llegar a `otra` (negativo si `otra` es anterior).
    pub fn dias_hasta(&self, otra: Fecha) -> i64 {
        otra.dias_civiles() - self.dias_civiles()
    }

    /// 0 = lunes ... 6 = domingo. El 1970-01-01 fue jueves.
    fn indice_semana(&self) -> usize {
        (self.dias_civiles() + 3).rem_euclid(7) as usize
    }

    /// "lunes 23 de noviembre"
    pub fn texto_largo(&self) -> String {
        format!(
            "{} {} de {}",
            DIAS_SEMANA[self.indice_semana()],
            self.dia,
            MESES[usize::from(self.mes.clamp(1, 12)) - 1]
        )
    }

    /// "23 nov"
    pub fn texto_corto(&self) -> String {
        format!(
            "{} {}",
            self.dia,
            MESES_CORTOS[usize::from(self.mes.clamp(1, 12)) - 1]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dias_hasta_en_el_mismo_mes() {
        assert_eq!(Fecha::new(2026, 11, 6).dias_hasta(HOY), 17);
        assert_eq!(HOY.dias_hasta(Fecha::new(2026, 11, 6)), -17);
        assert_eq!(HOY.dias_hasta(HOY), 0);
    }

    #[test]
    fn dias_hasta_cruza_meses_y_anios() {
        assert_eq!(Fecha::new(2026, 10, 31).dias_hasta(HOY), 23);
        assert_eq!(
            Fecha::new(2026, 12, 31).dias_hasta(Fecha::new(2027, 1, 1)),
            1
        );
        assert_eq!(Fecha::new(2025, 11, 23).dias_hasta(HOY), 365);
    }

    #[test]
    fn dias_hasta_respeta_anio_bisiesto() {
        assert_eq!(
            Fecha::new(2028, 2, 28).dias_hasta(Fecha::new(2028, 3, 1)),
            2
        );
        assert_eq!(
            Fecha::new(2026, 2, 28).dias_hasta(Fecha::new(2026, 3, 1)),
            1
        );
    }

    #[test]
    fn texto_largo_de_hoy() {
        assert_eq!(HOY.texto_largo(), "lunes 23 de noviembre");
    }

    #[test]
    fn texto_largo_otros_dias() {
        assert_eq!(
            Fecha::new(2026, 11, 6).texto_largo(),
            "viernes 6 de noviembre"
        );
        assert_eq!(
            Fecha::new(2026, 11, 18).texto_largo(),
            "miércoles 18 de noviembre"
        );
        assert_eq!(
            Fecha::new(2026, 11, 29).texto_largo(),
            "domingo 29 de noviembre"
        );
        assert_eq!(
            Fecha::new(2026, 12, 25).texto_largo(),
            "viernes 25 de diciembre"
        );
    }

    #[test]
    fn texto_corto_formato() {
        assert_eq!(HOY.texto_corto(), "23 nov");
        assert_eq!(Fecha::new(2026, 1, 5).texto_corto(), "5 ene");
        assert_eq!(Fecha::new(2026, 9, 30).texto_corto(), "30 sep");
    }

    #[test]
    fn orden_natural() {
        assert!(Fecha::new(2026, 11, 6) < HOY);
        assert!(Fecha::new(2027, 1, 1) > HOY);
    }
}
