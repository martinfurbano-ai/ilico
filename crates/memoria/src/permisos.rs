//! Reglas de que comparte cada area con las demas.
//!
//! Celia propone, Amanita revisa y registra, y el dueno del dato dice si. Todo son
//! funciones puras: devuelven vectores nuevos y nunca mutan la entrada.

use crate::model::{Area, Auditoria, EstadoRegla, Nivel, ReglaCompartir};

const REVISA: &str = "Amanita";

/// Cuando se muestra cada lectura aprobada, segun su posicion en la lista de reglas.
const CUANDO_LECTURAS: [&str; 6] = [
    "hace 1 hora",
    "hace 2 horas",
    "hace 3 horas",
    "hace 5 horas",
    "ayer, 9:10",
    "ayer, 17:40",
];
const CUANDO_BLOQUEO: &str = "hace 5 min";

/// Minusculas y sin tildes, para emparejar datos escritos de formas distintas.
fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => Some('a'),
            'é' | 'è' | 'ë' | 'ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' => Some('i'),
            'ó' | 'ò' | 'ö' | 'ô' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' => Some('u'),
            'ñ' => Some('n'),
            '\u{0300}'..='\u{036f}' => None,
            otro => Some(otro),
        })
        .collect()
}

fn nombre_area(a: Area) -> &'static str {
    match a {
        Area::Direccion => "Dirección",
        Area::Ventas => "Ventas",
        Area::Finanzas => "Finanzas",
        Area::Operaciones => "Operaciones",
        Area::Marketing => "Marketing",
        Area::Legal => "Legal",
        Area::Personas => "Personas",
    }
}

/// El honguito que cuida los datos de un area.
fn honguito_de(a: Area) -> &'static str {
    match a {
        Area::Direccion => "Celia",
        Area::Ventas => "Truffle",
        Area::Finanzas => "Reishi",
        Area::Operaciones => "Bolete",
        Area::Marketing => "Spore",
        Area::Legal => "Muscaria",
        Area::Personas => "Shiitake",
    }
}

/// Donde vive el dato de un area, tal como lo muestra el registro de Amanita.
fn ubicacion_de(a: Area) -> String {
    match a {
        Area::Operaciones => "Slack > #bodega".to_string(),
        otra => format!("Drive > {}", nombre_area(otra)),
    }
}

#[allow(clippy::too_many_arguments)]
fn regla(
    id: &str,
    de: Area,
    a: Area,
    dato: &str,
    nivel: Nivel,
    dueno_id: &str,
    por_que: &str,
) -> ReglaCompartir {
    ReglaCompartir {
        id: id.to_string(),
        de,
        a,
        dato: dato.to_string(),
        nivel,
        dueno_id: dueno_id.to_string(),
        estado: EstadoRegla::Propuesta,
        por_que: por_que.to_string(),
        revisa: REVISA.to_string(),
    }
}

/// Las reglas que Celia propone al terminar el onboarding. Todas nacen como Propuesta.
pub fn reglas_propuestas() -> Vec<ReglaCompartir> {
    vec![
        regla(
            "fin-ventas-cartera",
            Area::Finanzas,
            Area::Ventas,
            "Cartera por cliente",
            Nivel::Completo,
            "martin",
            "Ventas necesita saber cuánto debe cada cliente antes de ofrecer descuentos o cerrar pedidos.",
        ),
        regla(
            "fin-ventas-margenes",
            Area::Finanzas,
            Area::Ventas,
            "Márgenes por producto",
            Nivel::SoloResumen,
            "martin",
            "Basta un rango de margen para decidir descuentos, sin exponer el costo exacto de cada producto.",
        ),
        regla(
            "fin-ventas-nomina",
            Area::Finanzas,
            Area::Ventas,
            "Nómina",
            Nivel::Nunca,
            "martin",
            "La nómina es información personal y ninguna tarea de ventas la necesita.",
        ),
        regla(
            "ven-mkt-clientes",
            Area::Ventas,
            Area::Marketing,
            "Clientes y segmentos",
            Nivel::SoloResumen,
            "sofia",
            "Marketing arma campañas con los segmentos, pero no necesita contactos ni valores de cada cliente.",
        ),
        regla(
            "per-ventas-manual",
            Area::Personas,
            Area::Ventas,
            "Manual del colaborador",
            Nivel::Completo,
            "laura",
            "Es un documento para todo el equipo y Ventas lo consulta para responder dudas de su gente.",
        ),
        regla(
            "per-ventas-salarios",
            Area::Personas,
            Area::Ventas,
            "Salarios",
            Nivel::Nunca,
            "laura",
            "Los salarios son confidenciales y solo los ve quien administra a las personas.",
        ),
    ]
}

fn con_estado(reglas: &[ReglaCompartir], id: &str, estado: EstadoRegla) -> Vec<ReglaCompartir> {
    reglas
        .iter()
        .map(|r| {
            if r.id == id {
                ReglaCompartir {
                    estado,
                    ..r.clone()
                }
            } else {
                r.clone()
            }
        })
        .collect()
}

/// Devuelve las reglas con la de este id aprobada. Si el id no existe, queda todo igual.
pub fn aprobar(reglas: &[ReglaCompartir], id: &str) -> Vec<ReglaCompartir> {
    con_estado(reglas, id, EstadoRegla::Aprobada)
}

/// Devuelve las reglas con la de este id rechazada. Si el id no existe, queda todo igual.
pub fn rechazar(reglas: &[ReglaCompartir], id: &str) -> Vec<ReglaCompartir> {
    con_estado(reglas, id, EstadoRegla::Rechazada)
}

/// Que tan restrictivo es un nivel: mientras mas alto, menos se comparte.
fn restriccion(n: Nivel) -> u8 {
    match n {
        Nivel::Completo => 0,
        Nivel::SoloResumen => 1,
        Nivel::Nunca => 2,
    }
}

/// Cuanto puede ver el area `a` de este dato del area `de`. El dato se empareja sin tildes
/// ni mayusculas y por contiene (en cualquier sentido). Solo cuentan las reglas aprobadas: una
/// propuesta o una rechazada no tapa a una aprobada. Si varias aprobadas coinciden, gana la mas
/// restrictiva. Sin regla aprobada, es Nunca.
pub fn nivel_para(reglas: &[ReglaCompartir], de: Area, a: Area, dato: &str) -> Nivel {
    let buscado = normalizar(dato.trim());
    if buscado.trim().is_empty() {
        return Nivel::Nunca;
    }
    reglas
        .iter()
        .filter(|r| r.estado == EstadoRegla::Aprobada)
        .filter(|r| {
            let dato_regla = normalizar(&r.dato);
            // Un dato vacío contiene a todos y todos lo contienen: no se empareja.
            !dato_regla.trim().is_empty()
                && r.de == de
                && r.a == a
                && (dato_regla.contains(&buscado) || buscado.contains(&dato_regla))
        })
        .map(|r| r.nivel)
        .max_by_key(|n| restriccion(*n))
        .unwrap_or(Nivel::Nunca)
}

fn que_hizo_lectura(r: &ReglaCompartir) -> String {
    let dato = normalizar(&r.dato);
    if dato.contains("cartera") {
        return "leyó la hoja de cartera".to_string();
    }
    match r.nivel {
        Nivel::SoloResumen => format!(
            "preparó el resumen de {} para {}",
            r.dato.to_lowercase(),
            nombre_area(r.a)
        ),
        _ => format!("leyó {} para {}", r.dato.to_lowercase(), nombre_area(r.a)),
    }
}

fn linea_bloqueo(r: &ReglaCompartir) -> Auditoria {
    let permiso = if r.estado == EstadoRegla::Rechazada {
        "Regla rechazada por su dueño".to_string()
    } else {
        "Regla en Nunca".to_string()
    };
    Auditoria {
        honguito: REVISA.to_string(),
        que_hizo: format!(
            "bloqueó que {} lea {} de {}",
            nombre_area(r.a),
            r.dato.to_lowercase(),
            nombre_area(r.de)
        ),
        permiso,
        cuando: CUANDO_BLOQUEO.to_string(),
    }
}

/// Registro de Amanita: lo que leyó cada honguito y con que permiso, segun las reglas vigentes.
/// Siempre incluye la lectura de Truffle; suma una linea por regla aprobada y un bloqueo por
/// cada regla en Nunca o rechazada.
pub fn registro_auditoria(reglas: &[ReglaCompartir]) -> Vec<Auditoria> {
    let truffle = Auditoria {
        honguito: "Truffle".to_string(),
        que_hizo: "leyó 3 correos de Hotel Casa Verde".to_string(),
        permiso: "Permiso: correo de ventas".to_string(),
        cuando: "hace 12 min".to_string(),
    };
    let bloquea =
        |r: &ReglaCompartir| r.nivel == Nivel::Nunca || r.estado == EstadoRegla::Rechazada;
    let lecturas = reglas.iter().enumerate().filter_map(|(i, r)| {
        if r.estado != EstadoRegla::Aprobada || bloquea(r) {
            return None;
        }
        let cuando = CUANDO_LECTURAS[i.min(CUANDO_LECTURAS.len() - 1)];
        Some(Auditoria {
            honguito: honguito_de(r.de).to_string(),
            que_hizo: que_hizo_lectura(r),
            permiso: format!("Permiso: {}", ubicacion_de(r.de)),
            cuando: cuando.to_string(),
        })
    });
    let bloqueos = reglas.iter().filter(|r| bloquea(r)).map(linea_bloqueo);
    std::iter::once(truffle)
        .chain(lecturas)
        .chain(bloqueos)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EstadoRegla;

    fn estado_de(reglas: &[ReglaCompartir], id: &str) -> EstadoRegla {
        reglas
            .iter()
            .find(|r| r.id == id)
            .expect("regla existe")
            .estado
    }

    fn id_de(reglas: &[ReglaCompartir], dato_parcial: &str) -> String {
        reglas
            .iter()
            .find(|r| normalizar(&r.dato).contains(dato_parcial))
            .expect("regla con ese dato")
            .id
            .clone()
    }

    #[test]
    fn propuestas_son_las_seis_de_o4_todas_en_propuesta() {
        let reglas = reglas_propuestas();
        assert_eq!(reglas.len(), 6);
        assert!(reglas.iter().all(|r| r.estado == EstadoRegla::Propuesta));
        assert!(reglas.iter().all(|r| r.revisa == "Amanita"));
        assert!(reglas.iter().all(|r| !r.dueno_id.is_empty()));
        assert!(reglas.iter().all(|r| !r.por_que.is_empty()));
        assert!(reglas.iter().all(|r| !r.por_que.contains('\u{2014}')));
        let mut ids: Vec<&str> = reglas.iter().map(|r| r.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 6, "ids unicos");
    }

    #[test]
    fn propuestas_tienen_los_niveles_de_o4() {
        let reglas = reglas_propuestas();
        let nivel = |de, a, dato: &str| {
            reglas
                .iter()
                .find(|r| r.de == de && r.a == a && normalizar(&r.dato).contains(dato))
                .map(|r| r.nivel)
        };
        assert_eq!(
            nivel(Area::Finanzas, Area::Ventas, "cartera"),
            Some(Nivel::Completo)
        );
        assert_eq!(
            nivel(Area::Finanzas, Area::Ventas, "margenes"),
            Some(Nivel::SoloResumen)
        );
        assert_eq!(
            nivel(Area::Finanzas, Area::Ventas, "nomina"),
            Some(Nivel::Nunca)
        );
        assert_eq!(
            nivel(Area::Ventas, Area::Marketing, "clientes"),
            Some(Nivel::SoloResumen)
        );
        assert_eq!(
            nivel(Area::Personas, Area::Ventas, "manual"),
            Some(Nivel::Completo)
        );
        assert_eq!(
            nivel(Area::Personas, Area::Ventas, "salarios"),
            Some(Nivel::Nunca)
        );
    }

    #[test]
    fn aprobar_no_muta_la_entrada_y_cambia_solo_esa_regla() {
        let reglas = reglas_propuestas();
        let copia = reglas.clone();
        let id = id_de(&reglas, "cartera");
        let nuevas = aprobar(&reglas, &id);
        assert_eq!(reglas, copia, "la entrada no cambia");
        assert_eq!(estado_de(&nuevas, &id), EstadoRegla::Aprobada);
        let otras_iguales = nuevas
            .iter()
            .zip(reglas.iter())
            .filter(|(n, _)| n.id != id)
            .all(|(n, o)| n == o);
        assert!(otras_iguales);
    }

    #[test]
    fn rechazar_no_muta_la_entrada_y_cambia_solo_esa_regla() {
        let reglas = reglas_propuestas();
        let copia = reglas.clone();
        let id = id_de(&reglas, "margenes");
        let nuevas = rechazar(&reglas, &id);
        assert_eq!(reglas, copia);
        assert_eq!(estado_de(&nuevas, &id), EstadoRegla::Rechazada);
        assert_eq!(
            nuevas
                .iter()
                .filter(|r| r.estado == EstadoRegla::Rechazada)
                .count(),
            1
        );
    }

    #[test]
    fn aprobar_y_rechazar_con_id_inexistente_no_cambian_nada() {
        let reglas = reglas_propuestas();
        assert_eq!(aprobar(&reglas, "no-existe"), reglas);
        assert_eq!(rechazar(&reglas, "no-existe"), reglas);
        assert_eq!(aprobar(&[], "x"), Vec::<ReglaCompartir>::new());
    }

    #[test]
    fn nivel_para_es_nunca_mientras_la_regla_no_esta_aprobada() {
        let reglas = reglas_propuestas();
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "cartera"),
            Nivel::Nunca,
            "propuesta no vale"
        );
        let id = id_de(&reglas, "cartera");
        let rechazadas = rechazar(&reglas, &id);
        assert_eq!(
            nivel_para(&rechazadas, Area::Finanzas, Area::Ventas, "cartera"),
            Nivel::Nunca
        );
    }

    #[test]
    fn nivel_para_cambia_al_aprobar() {
        let reglas = reglas_propuestas();
        let id = id_de(&reglas, "cartera");
        let id_mar = id_de(&reglas, "margenes");
        let aprobadas = aprobar(&aprobar(&reglas, &id), &id_mar);
        assert_eq!(
            nivel_para(&aprobadas, Area::Finanzas, Area::Ventas, "cartera"),
            Nivel::Completo
        );
        assert_eq!(
            nivel_para(&aprobadas, Area::Finanzas, Area::Ventas, "margenes"),
            Nivel::SoloResumen
        );
    }

    #[test]
    fn nivel_para_empareja_sin_tildes_ni_mayusculas_y_por_contiene() {
        let reglas = aprobar(&reglas_propuestas(), "fin-ventas-cartera");
        for dato in [
            "cartera",
            "CARTERA",
            "Cartera por cliente",
            "  Cartera por Cliente ",
        ] {
            assert_eq!(
                nivel_para(&reglas, Area::Finanzas, Area::Ventas, dato),
                Nivel::Completo,
                "{dato}"
            );
        }
        let reglas = aprobar(&reglas_propuestas(), "fin-ventas-margenes");
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "MÁRGENES"),
            Nivel::SoloResumen
        );
    }

    #[test]
    fn nivel_para_sin_regla_o_con_otra_direccion_es_nunca() {
        let reglas = aprobar(&reglas_propuestas(), "fin-ventas-cartera");
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "precios"),
            Nivel::Nunca
        );
        assert_eq!(
            nivel_para(&reglas, Area::Ventas, Area::Finanzas, "cartera"),
            Nivel::Nunca
        );
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Marketing, "cartera"),
            Nivel::Nunca
        );
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "  "),
            Nivel::Nunca
        );
        assert_eq!(
            nivel_para(&[], Area::Finanzas, Area::Ventas, "cartera"),
            Nivel::Nunca
        );
    }

    #[test]
    fn nivel_para_ignora_lo_no_aprobado_antes_de_buscar() {
        let regla = |id: &str, dato: &str, nivel, estado| ReglaCompartir {
            id: id.to_string(),
            de: Area::Finanzas,
            a: Area::Ventas,
            dato: dato.to_string(),
            nivel,
            dueno_id: "martin".to_string(),
            estado,
            por_que: "prueba".to_string(),
            revisa: "Amanita".to_string(),
        };
        // Una regla rechazada que aparece primero no tapa a la aprobada.
        let reglas = vec![
            regla(
                "a",
                "Cartera por cliente",
                Nivel::Nunca,
                EstadoRegla::Rechazada,
            ),
            regla("b", "Cartera", Nivel::SoloResumen, EstadoRegla::Aprobada),
        ];
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "cartera"),
            Nivel::SoloResumen
        );
        // Una propuesta tampoco tapa a la aprobada.
        let reglas = vec![
            regla(
                "a",
                "Cartera por cliente",
                Nivel::Nunca,
                EstadoRegla::Propuesta,
            ),
            regla("b", "Cartera", Nivel::Completo, EstadoRegla::Aprobada),
        ];
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "cartera"),
            Nivel::Completo
        );
    }

    #[test]
    fn nivel_para_ignora_reglas_con_el_dato_vacio() {
        let regla = |dato: &str, nivel| ReglaCompartir {
            id: "vacia".to_string(),
            de: Area::Finanzas,
            a: Area::Ventas,
            dato: dato.to_string(),
            nivel,
            dueno_id: "martin".to_string(),
            estado: EstadoRegla::Aprobada,
            por_que: "prueba".to_string(),
            revisa: "Amanita".to_string(),
        };
        // Un dato vacío, o que al normalizarse queda vacío, no empareja con nada.
        for dato in ["", "   ", "\u{0301}"] {
            let reglas = vec![regla(dato, Nivel::Completo)];
            assert_eq!(
                nivel_para(&reglas, Area::Finanzas, Area::Ventas, "cartera"),
                Nivel::Nunca,
                "dato {dato:?}"
            );
        }
        // Y no tapa a la regla buena que sí empareja.
        let reglas = vec![
            regla("", Nivel::Nunca),
            regla("Cartera", Nivel::SoloResumen),
        ];
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "cartera"),
            Nivel::SoloResumen
        );
    }

    #[test]
    fn nivel_para_con_varias_aprobadas_toma_la_mas_restrictiva() {
        let regla = |id: &str, nivel| ReglaCompartir {
            id: id.to_string(),
            de: Area::Finanzas,
            a: Area::Ventas,
            dato: "Cartera por cliente".to_string(),
            nivel,
            dueno_id: "martin".to_string(),
            estado: EstadoRegla::Aprobada,
            por_que: "prueba".to_string(),
            revisa: "Amanita".to_string(),
        };
        let casos = [
            (
                vec![Nivel::Completo, Nivel::SoloResumen],
                Nivel::SoloResumen,
            ),
            (
                vec![Nivel::SoloResumen, Nivel::Completo],
                Nivel::SoloResumen,
            ),
            (
                vec![Nivel::Completo, Nivel::Nunca, Nivel::SoloResumen],
                Nivel::Nunca,
            ),
            (vec![Nivel::Nunca, Nivel::Completo], Nivel::Nunca),
            (vec![Nivel::Completo, Nivel::Completo], Nivel::Completo),
        ];
        for (niveles, esperado) in casos {
            let reglas: Vec<ReglaCompartir> = niveles
                .iter()
                .enumerate()
                .map(|(i, n)| regla(&format!("r{i}"), *n))
                .collect();
            assert_eq!(
                nivel_para(&reglas, Area::Finanzas, Area::Ventas, "cartera"),
                esperado,
                "{niveles:?}"
            );
        }
    }

    #[test]
    fn nomina_aprobada_sigue_siendo_nunca() {
        let reglas = aprobar(&reglas_propuestas(), "fin-ventas-nomina");
        assert_eq!(
            nivel_para(&reglas, Area::Finanzas, Area::Ventas, "nómina"),
            Nivel::Nunca
        );
    }

    #[test]
    fn registro_siempre_incluye_a_truffle() {
        let lineas = registro_auditoria(&[]);
        assert_eq!(lineas.len(), 1);
        assert_eq!(lineas[0].honguito, "Truffle");
        assert_eq!(lineas[0].que_hizo, "leyó 3 correos de Hotel Casa Verde");
        assert_eq!(lineas[0].permiso, "Permiso: correo de ventas");
        assert_eq!(lineas[0].cuando, "hace 12 min");
    }

    #[test]
    fn registro_trae_la_linea_de_reishi_al_aprobar_cartera() {
        let reglas = aprobar(&reglas_propuestas(), "fin-ventas-cartera");
        let lineas = registro_auditoria(&reglas);
        let reishi = lineas
            .iter()
            .find(|l| l.honguito == "Reishi")
            .expect("linea de Reishi");
        assert_eq!(reishi.que_hizo, "leyó la hoja de cartera");
        assert_eq!(reishi.permiso, "Permiso: Drive > Finanzas");
        assert_eq!(reishi.cuando, "hace 1 hora");
    }

    #[test]
    fn registro_cambia_al_aprobar_y_no_lee_lo_no_aprobado() {
        let reglas = reglas_propuestas();
        let antes = registro_auditoria(&reglas);
        assert!(antes.iter().all(|l| l.honguito != "Reishi"));
        let despues = registro_auditoria(&aprobar(&reglas, "fin-ventas-cartera"));
        assert_ne!(antes, despues);
        assert!(despues.len() > antes.len());
    }

    #[test]
    fn registro_bloquea_cada_regla_nunca_o_rechazada() {
        let reglas = reglas_propuestas();
        let bloqueos = |l: &[Auditoria]| l.iter().filter(|x| x.honguito == "Amanita").count();
        // Dos reglas en Nunca (nomina, salarios) ya cuentan como bloqueadas.
        assert_eq!(bloqueos(&registro_auditoria(&reglas)), 2);
        let con_rechazo = rechazar(&reglas, "fin-ventas-margenes");
        let lineas = registro_auditoria(&con_rechazo);
        assert_eq!(bloqueos(&lineas), 3);
        assert!(
            lineas
                .iter()
                .filter(|l| l.honguito == "Amanita")
                .all(|l| l.que_hizo.starts_with("bloqueó"))
        );
        // Una regla Nunca y rechazada genera una sola linea.
        let doble = rechazar(&con_rechazo, "fin-ventas-nomina");
        assert_eq!(bloqueos(&registro_auditoria(&doble)), 3);
    }

    #[test]
    fn registro_sin_rayas_largas() {
        let reglas = rechazar(
            &aprobar(&reglas_propuestas(), "fin-ventas-cartera"),
            "fin-ventas-margenes",
        );
        for l in registro_auditoria(&reglas) {
            let todo = format!("{} {} {} {}", l.honguito, l.que_hizo, l.permiso, l.cuando);
            assert!(!todo.contains('\u{2014}'), "{todo}");
        }
    }
}
