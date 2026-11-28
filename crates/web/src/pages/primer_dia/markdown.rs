//! Lector mínimo de markdown para mostrar los archivos del cerebro de forma legible.
//!
//! Solo entiende lo que escribe memoria::cerebro: frontmatter, títulos, listas, tablas, líneas
//! sueltas, negrita, cursiva y enlaces [[así]]. Cada línea con texto es su propio bloque (así se
//! leen mejor las fichas, que usan una línea por dato). Nada de inner_html: todo sale como nodos.

/// Un trozo de texto dentro de una línea.
#[derive(Clone, Debug, PartialEq)]
pub enum Trozo {
    Texto(String),
    Negrita(String),
    Cursiva(String),
    /// Enlace interno estilo [[Martín]].
    Enlace(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Bloque {
    Titulo {
        nivel: u8,
        texto: Vec<Trozo>,
    },
    Parrafo(Vec<Trozo>),
    Lista {
        ordenada: bool,
        items: Vec<Vec<Trozo>>,
    },
    Tabla {
        cabecera: Vec<Vec<Trozo>>,
        filas: Vec<Vec<Vec<Trozo>>>,
    },
    Linea,
}

/// Un archivo ya leído: el frontmatter tal cual (sin las rayas) y el cuerpo en bloques.
#[derive(Clone, Debug, PartialEq)]
pub struct Lectura {
    pub datos: Option<String>,
    pub bloques: Vec<Bloque>,
}

/// Títulos que memoria escribe en inglés o con el inglés entre paréntesis (así los lee otra IA).
/// En la vista solo va el español. El archivo no cambia.
const TITULOS_SOLO_INGLES: [(&str, &str); 2] = [("Memory", "Memoria"), ("About Me", "Sobre mí")];
const PARENTESIS_EN_INGLES: [&str; 12] = [
    "Me",
    "Current Focus",
    "People",
    "Tools I Use",
    "Key Terms",
    "Vault Map",
    "Rules",
    "Identity",
    "Work",
    "Relationships",
    "Boundaries",
    "Notes",
];

/// El título como lo ve una persona de ventas: sin el paréntesis en inglés y con los que solo
/// vienen en inglés traducidos. Cualquier otro título pasa igual.
pub fn titulo_en_espanol(titulo: &str) -> String {
    let t = titulo.trim();
    if let Some((_, es)) = TITULOS_SOLO_INGLES.iter().find(|(en, _)| *en == t) {
        return (*es).to_string();
    }
    if let Some((cabeza, resto)) = t.rsplit_once(" (") {
        let dentro = resto.strip_suffix(')').unwrap_or("");
        if PARENTESIS_EN_INGLES.contains(&dentro) && !cabeza.trim().is_empty() {
            return cabeza.trim().to_string();
        }
    }
    t.to_string()
}

/// La lectura con los títulos en español. Devuelve una lectura nueva; la de entrada no cambia.
pub fn lectura_en_espanol(lectura: &Lectura) -> Lectura {
    let bloques = lectura
        .bloques
        .iter()
        .map(|b| match b {
            Bloque::Titulo { nivel, texto } => Bloque::Titulo {
                nivel: *nivel,
                texto: texto_en_espanol(texto),
            },
            otro => otro.clone(),
        })
        .collect();
    Lectura {
        datos: lectura.datos.clone(),
        bloques,
    }
}

fn texto_en_espanol(texto: &[Trozo]) -> Vec<Trozo> {
    match texto {
        [Trozo::Texto(s)] => vec![Trozo::Texto(titulo_en_espanol(s))],
        otro => otro.to_vec(),
    }
}

/// Parte una línea en trozos. Lo que no cierra (un asterisco suelto) queda como texto.
pub fn trozos(linea: &str) -> Vec<Trozo> {
    let mut salida = Vec::new();
    let mut tramo = String::new();
    let mut resto = linea;
    while let Some(c) = resto.chars().next() {
        if let Some((trozo, sigue)) = marca(resto) {
            if !tramo.is_empty() {
                salida.push(Trozo::Texto(std::mem::take(&mut tramo)));
            }
            salida.push(trozo);
            resto = sigue;
            continue;
        }
        tramo.push(c);
        resto = &resto[c.len_utf8()..];
    }
    if !tramo.is_empty() {
        salida.push(Trozo::Texto(tramo));
    }
    salida
}

/// Si el texto empieza con una marca que cierra (**negrita**, [[enlace]], *cursiva*),
/// devuelve el trozo y lo que queda después.
fn marca(texto: &str) -> Option<(Trozo, &str)> {
    let cerrada = |abre: &str, cierra: &str| {
        let dentro = texto.strip_prefix(abre)?;
        let fin = dentro.find(cierra).filter(|&i| i > 0)?;
        Some((&dentro[..fin], &dentro[fin + cierra.len()..]))
    };
    if let Some((dentro, sigue)) = cerrada("**", "**") {
        return Some((Trozo::Negrita(dentro.to_string()), sigue));
    }
    if let Some((dentro, sigue)) = cerrada("[[", "]]") {
        return Some((Trozo::Enlace(dentro.to_string()), sigue));
    }
    let tras = texto.strip_prefix('*')?;
    if tras.starts_with(char::is_whitespace) || tras.starts_with('*') {
        return None;
    }
    let (dentro, sigue) = cerrada("*", "*")?;
    Some((Trozo::Cursiva(dentro.to_string()), sigue))
}

/// Separa el frontmatter (entre dos rayas "---" al inicio). Sin cierre, no hay frontmatter.
fn separar_datos(contenido: &str) -> (Option<String>, Vec<&str>) {
    let lineas: Vec<&str> = contenido.lines().collect();
    let abre = lineas.first().is_some_and(|l| l.trim() == "---");
    let cierre = abre
        .then(|| lineas.iter().skip(1).position(|l| l.trim() == "---"))
        .flatten();
    match cierre {
        Some(i) => (Some(lineas[1..=i].join("\n")), lineas[i + 2..].to_vec()),
        None => (None, lineas),
    }
}

fn es_regla(linea: &str) -> bool {
    let l = linea.trim();
    l.len() >= 3 && (l.chars().all(|c| c == '-') || l.chars().all(|c| c == '*'))
}

fn titulo_de(linea: &str) -> Option<(u8, &str)> {
    let marcas = linea.chars().take_while(|&c| c == '#').count();
    let texto = linea[marcas..].strip_prefix(' ')?;
    (1..=6)
        .contains(&marcas)
        .then_some((marcas as u8, texto.trim()))
}

fn viñeta_de(linea: &str) -> Option<&str> {
    let l = linea.trim_start();
    l.strip_prefix("- ")
        .or_else(|| l.strip_prefix("* "))
        .map(str::trim)
}

fn numerada_de(linea: &str) -> Option<&str> {
    let l = linea.trim_start();
    let digitos = l.chars().take_while(char::is_ascii_digit).count();
    if digitos == 0 {
        return None;
    }
    l[digitos..].strip_prefix(". ").map(str::trim)
}

fn item_de(linea: &str, ordenada: bool) -> Option<&str> {
    if ordenada {
        numerada_de(linea)
    } else {
        viñeta_de(linea)
    }
}

fn celdas(linea: &str) -> Vec<Vec<Trozo>> {
    let l = linea.trim();
    let l = l.strip_prefix('|').unwrap_or(l);
    let l = l.strip_suffix('|').unwrap_or(l);
    l.split('|').map(|c| trozos(c.trim())).collect()
}

fn es_separador_de_tabla(linea: &str) -> bool {
    linea.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) && linea.contains('-')
}

/// Lee un archivo markdown completo.
pub fn leer(contenido: &str) -> Lectura {
    let (datos, lineas) = separar_datos(contenido);
    let mut bloques: Vec<Bloque> = Vec::new();
    let mut i = 0;
    while i < lineas.len() {
        let linea = lineas[i].trim_end();
        let util = linea.trim();
        if util.is_empty() {
            i += 1;
            continue;
        }
        if es_regla(util) {
            bloques.push(Bloque::Linea);
            i += 1;
        } else if let Some((nivel, texto)) = titulo_de(util) {
            bloques.push(Bloque::Titulo {
                nivel,
                texto: trozos(texto),
            });
            i += 1;
        } else if util.starts_with('|') {
            let fin = lineas[i..]
                .iter()
                .position(|l| !l.trim().starts_with('|'))
                .map_or(lineas.len(), |n| i + n);
            let filas: Vec<&str> = lineas[i..fin]
                .iter()
                .map(|l| l.trim())
                .filter(|l| !es_separador_de_tabla(l))
                .collect();
            let cabecera = filas.first().map(|l| celdas(l)).unwrap_or_default();
            let cuerpo = filas.iter().skip(1).map(|l| celdas(l)).collect();
            bloques.push(Bloque::Tabla {
                cabecera,
                filas: cuerpo,
            });
            i = fin;
        } else if viñeta_de(util).is_some() || numerada_de(util).is_some() {
            let ordenada = viñeta_de(util).is_none();
            let fin = lineas[i..]
                .iter()
                .position(|l| item_de(l, ordenada).is_none())
                .map_or(lineas.len(), |n| i + n);
            let items = lineas[i..fin]
                .iter()
                .filter_map(|l| item_de(l, ordenada))
                .map(trozos)
                .collect();
            bloques.push(Bloque::Lista { ordenada, items });
            i = fin;
        } else {
            bloques.push(Bloque::Parrafo(trozos(util)));
            i += 1;
        }
    }
    Lectura { datos, bloques }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn t(s: &str) -> Trozo {
        Trozo::Texto(s.to_string())
    }

    #[test]
    fn separa_el_frontmatter_del_cuerpo() {
        let l = leer("---\ntype: memory\nowner: \"Sofía\"\n---\n\n# Memory\n");
        assert_eq!(l.datos.as_deref(), Some("type: memory\nowner: \"Sofía\""));
        assert_eq!(
            l.bloques,
            vec![Bloque::Titulo {
                nivel: 1,
                texto: vec![t("Memory")]
            }]
        );
    }

    #[test]
    fn sin_frontmatter_o_sin_cierre_todo_es_cuerpo() {
        let l = leer("# Hola\nTexto");
        assert_eq!(l.datos, None);
        assert_eq!(l.bloques.len(), 2);
        let abierto = leer("---\ntype: x\n# Titulo");
        assert_eq!(abierto.datos, None);
        assert!(!abierto.bloques.is_empty());
    }

    #[test]
    fn titulos_por_nivel() {
        let l = leer("# Uno\n## Dos\n### Tres\n#sin espacio");
        assert_eq!(
            l.bloques[0],
            Bloque::Titulo {
                nivel: 1,
                texto: vec![t("Uno")]
            }
        );
        assert_eq!(
            l.bloques[1],
            Bloque::Titulo {
                nivel: 2,
                texto: vec![t("Dos")]
            }
        );
        assert_eq!(
            l.bloques[2],
            Bloque::Titulo {
                nivel: 3,
                texto: vec![t("Tres")]
            }
        );
        assert_eq!(l.bloques[3], Bloque::Parrafo(vec![t("#sin espacio")]));
    }

    #[test]
    fn listas_con_viñetas_y_numeradas() {
        let l = leer("- uno\n- dos\n\n1. primero\n2. segundo");
        assert_eq!(
            l.bloques[0],
            Bloque::Lista {
                ordenada: false,
                items: vec![vec![t("uno")], vec![t("dos")]]
            }
        );
        assert_eq!(
            l.bloques[1],
            Bloque::Lista {
                ordenada: true,
                items: vec![vec![t("primero")], vec![t("segundo")]]
            }
        );
    }

    #[test]
    fn tabla_sin_la_fila_separadora() {
        let l = leer("| A | B |\n|---|---|\n| 1 | **2** |\n\nDespués");
        assert_eq!(
            l.bloques[0],
            Bloque::Tabla {
                cabecera: vec![vec![t("A")], vec![t("B")]],
                filas: vec![vec![vec![t("1")], vec![Trozo::Negrita("2".to_string())]]],
            }
        );
        assert_eq!(l.bloques[1], Bloque::Parrafo(vec![t("Después")]));
    }

    #[test]
    fn negrita_cursiva_y_enlaces() {
        assert_eq!(
            trozos("**Área:** Finanzas con [[Martín]] y *calma*"),
            vec![
                Trozo::Negrita("Área:".to_string()),
                t(" Finanzas con "),
                Trozo::Enlace("Martín".to_string()),
                t(" y "),
                Trozo::Cursiva("calma".to_string()),
            ]
        );
    }

    #[test]
    fn lo_que_no_cierra_queda_como_texto() {
        assert_eq!(trozos("2 * 3 = 6"), vec![t("2 * 3 = 6")]);
        assert_eq!(trozos("**abierta"), vec![t("**abierta")]);
        assert_eq!(trozos("[[abierto"), vec![t("[[abierto")]);
        assert_eq!(trozos(""), Vec::<Trozo>::new());
    }

    #[test]
    fn linea_sola_es_una_regla_y_cada_linea_es_un_bloque() {
        let l = leer("uno\ndos\n---\n*Cursiva sola.*\n* viñeta");
        assert_eq!(l.bloques[0], Bloque::Parrafo(vec![t("uno")]));
        assert_eq!(l.bloques[1], Bloque::Parrafo(vec![t("dos")]));
        assert_eq!(l.bloques[2], Bloque::Linea);
        assert_eq!(
            l.bloques[3],
            Bloque::Parrafo(vec![Trozo::Cursiva("Cursiva sola.".to_string())])
        );
        assert_eq!(
            l.bloques[4],
            Bloque::Lista {
                ordenada: false,
                items: vec![vec![t("viñeta")]]
            }
        );
    }

    #[test]
    fn los_nueve_archivos_del_onboarding_se_leen_sin_marcas_sueltas() {
        use memoria::{
            cerebro::archivos_onboarding, corpus::andina, fecha::HOY, permisos::reglas_propuestas,
        };
        let archivos = archivos_onboarding(&andina(), &[], &[], &reglas_propuestas(), HOY);
        assert_eq!(archivos.len(), 9);
        for a in archivos {
            let l = leer(&a.contenido);
            assert!(l.datos.is_some(), "{} sin frontmatter", a.ruta);
            assert!(!l.bloques.is_empty(), "{} sin cuerpo", a.ruta);
            let sueltas = |ts: &[Trozo]| {
                ts.iter()
                    .any(|x| matches!(x, Trozo::Texto(s) if s.contains("**") || s.contains("[[")))
            };
            for b in &l.bloques {
                let malo = match b {
                    Bloque::Titulo { texto, .. } | Bloque::Parrafo(texto) => sueltas(texto),
                    Bloque::Lista { items, .. } => items.iter().any(|i| sueltas(i)),
                    Bloque::Tabla { cabecera, filas } => {
                        cabecera.iter().any(|c| sueltas(c))
                            || filas.iter().flatten().any(|c| sueltas(c))
                    }
                    Bloque::Linea => false,
                };
                assert!(!malo, "{}: marca suelta en {:?}", a.ruta, b);
            }
        }
    }

    #[test]
    fn el_titulo_pierde_el_parentesis_en_ingles() {
        assert_eq!(titulo_en_espanol("Yo (Me)"), "Yo");
        assert_eq!(
            titulo_en_espanol("Foco actual (Current Focus)"),
            "Foco actual"
        );
        assert_eq!(titulo_en_espanol("Gente (People)"), "Gente");
        assert_eq!(
            titulo_en_espanol("Herramientas que uso (Tools I Use)"),
            "Herramientas que uso"
        );
        assert_eq!(
            titulo_en_espanol("Términos clave (Key Terms)"),
            "Términos clave"
        );
        assert_eq!(
            titulo_en_espanol("Mapa del cerebro (Vault Map)"),
            "Mapa del cerebro"
        );
        assert_eq!(titulo_en_espanol("Reglas (Rules)"), "Reglas");
        assert_eq!(titulo_en_espanol("Identidad (Identity)"), "Identidad");
        assert_eq!(titulo_en_espanol("Trabajo (Work)"), "Trabajo");
        assert_eq!(
            titulo_en_espanol("Relaciones (Relationships)"),
            "Relaciones"
        );
        assert_eq!(titulo_en_espanol("Límites (Boundaries)"), "Límites");
        assert_eq!(titulo_en_espanol("Notas (Notes)"), "Notas");
    }

    #[test]
    fn los_titulos_solo_en_ingles_se_traducen() {
        assert_eq!(titulo_en_espanol("Memory"), "Memoria");
        assert_eq!(titulo_en_espanol("About Me"), "Sobre mí");
    }

    #[test]
    fn un_titulo_en_espanol_o_con_otro_parentesis_no_cambia() {
        assert_eq!(
            titulo_en_espanol("Permisos entre áreas"),
            "Permisos entre áreas"
        );
        assert_eq!(titulo_en_espanol("Cartera (USD)"), "Cartera (USD)");
        assert_eq!(titulo_en_espanol("Qué sigue"), "Qué sigue");
        assert_eq!(
            titulo_en_espanol("Dónde vive cada cosa"),
            "Dónde vive cada cosa"
        );
    }

    #[test]
    fn la_lectura_en_espanol_cambia_solo_los_titulos_y_no_toca_la_original() {
        let original = leer(
            "---\ntype: memory\n---\n# Memory\n## Yo (Me)\nSofía es jefa. (Me)\n- Rules (Rules)",
        );
        let vista = lectura_en_espanol(&original);
        assert_eq!(vista.datos, original.datos);
        assert_eq!(
            vista.bloques[0],
            Bloque::Titulo {
                nivel: 1,
                texto: vec![t("Memoria")]
            }
        );
        assert_eq!(
            vista.bloques[1],
            Bloque::Titulo {
                nivel: 2,
                texto: vec![t("Yo")]
            }
        );
        // Párrafos y listas quedan como estaban.
        assert_eq!(vista.bloques[2..], original.bloques[2..]);
        // La entrada no se mutó.
        assert_eq!(
            original.bloques[0],
            Bloque::Titulo {
                nivel: 1,
                texto: vec![t("Memory")]
            }
        );
    }
}
