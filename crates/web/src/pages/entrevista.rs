//! Pantalla Entrevista (W2): Celia hace cinco preguntas y el mapa crece al lado.
//!
//! La lógica de abajo es pura (sin web_sys) y tiene pruebas nativas. La vista va después.

use std::time::Duration;

use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout, set_timeout_with_handle};
use leptos::{ev, html, prelude::*};
use leptos_meta::Title;
use leptos_router::components::A;
use memoria::model::{Cita, Corpus, Fuente, Persona, Tono};
use wasm_bindgen::JsCast;
use web_sys::{ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::MapaVivo;
use super::mapa::movimiento_reducido;
use crate::components::{
    AppShell, Avatar, Boton, ChipFuente, DeDondeSalio, Encabezado, Estado, Fila, Pensando, Tarjeta,
    Variante,
};
use crate::estado::{EstadoApp, RespuestaEntrevista};

/// Número de preguntas de la entrevista (CONCEPTO v2, O2).
pub(super) const TOTAL_PREGUNTAS: usize = 5;
/// Preguntas cuyo número usa cerebro::archivos_onboarding.
const ID_SOFIA: &str = "sofia";
/// Lo que tarda Celia en "leer" antes de la siguiente pregunta (que se note el trabajo, sin hacer esperar).
const RETRASO_CELIA_MS: u64 = 900;
/// Alto mínimo táctil (la hoja de estilos da 40 px a .opcion). Se pide en docs/status/W2.md. Es 46 y
/// no 44: con el redondeo a subpíxeles un alto de 44 exactos a veces mide 43,99.
const ALTO_TACTIL: &str = "min-height: 46px";
/// El título que recibe el foco por código no dibuja aro y deja sitio bajo la barra fija.
const FOCO_TITULO: &str = "outline: none; scroll-margin-top: 96px";
/// 16 px evita que Safari del iPhone haga zoom al enfocar el campo.
const TEXTO_CAMPO: &str = "font-size: 16px";

/// Fuentes que Laura ya conectó, en el orden en que se muestran y se dibujan.
pub(super) const FUENTES_DE_LAURA: [Fuente; 6] = [
    Fuente::Gmail,
    Fuente::Drive,
    Fuente::WhatsApp,
    Fuente::Slack,
    Fuente::Calendar,
    Fuente::Reunion,
];

/// Suave, salvo que la persona pida menos movimiento.
fn comportamiento_scroll(reducido: bool) -> ScrollBehavior {
    if reducido {
        ScrollBehavior::Auto
    } else {
        ScrollBehavior::Smooth
    }
}

/// Foco sin que el navegador salte: el desplazamiento lo hace `centrar_en_pantalla`.
fn enfocar_sin_saltar(el: &web_sys::HtmlElement) {
    let opciones = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opciones, &"preventScroll".into(), &true.into());
    let funcion = js_sys::Reflect::get(el, &"focus".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    match funcion {
        Some(f) => {
            let _ = f.call1(el, &opciones);
        }
        None => {
            let _ = el.focus();
        }
    }
}

/// Barra superior fija (el margen de desplazamiento de la tarjeta, 96 px, la deja libre).
const MARGEN_SUPERIOR_PX: f64 = 90.0;
/// Barra inferior flotante del teléfono más la zona segura.
const MARGEN_INFERIOR_PX: f64 = 88.0;

/// Dónde se alinea la tarjeta de la pregunta al llegar a la pantalla.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Alineacion {
    /// Cabe entera: al centro.
    Centro,
    /// No cabe: se alinea por arriba para que se lea el título y no se corte lo primero.
    Arriba,
}

/// Centra la tarjeta si cabe entre las barras; si no cabe, la alinea por arriba.
pub(super) fn alineacion_de_tarjeta(alto_tarjeta: f64, alto_ventana: f64) -> Alineacion {
    let libre = alto_ventana - MARGEN_SUPERIOR_PX - MARGEN_INFERIOR_PX;
    if alto_tarjeta > libre {
        Alineacion::Arriba
    } else {
        Alineacion::Centro
    }
}

/// Lleva la tarjeta a la vista: al centro si cabe, por arriba si no (así la fila de botones
/// no queda bajo la barra y el título no queda cortado).
fn centrar_en_pantalla(el: &web_sys::Element) {
    let alto_tarjeta = el.get_bounding_client_rect().height();
    let alto_ventana = web_sys::window()
        .and_then(|w| w.inner_height().ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(f64::INFINITY);
    let bloque = match alineacion_de_tarjeta(alto_tarjeta, alto_ventana) {
        Alineacion::Centro => ScrollLogicalPosition::Center,
        Alineacion::Arriba => ScrollLogicalPosition::Start,
    };
    let opciones = ScrollIntoViewOptions::new();
    opciones.set_behavior(comportamiento_scroll(movimiento_reducido()));
    opciones.set_block(bloque);
    el.scroll_into_view_with_scroll_into_view_options(&opciones);
}

/// Por qué Continuar o Terminar está apagado. `None` cuando ya se puede avanzar.
pub(super) fn ayuda_para_continuar(puede: bool, es_ultima: bool) -> Option<&'static str> {
    match (puede, es_ultima) {
        (true, _) => None,
        (false, true) => Some("Elige al menos una opción o escribe la tuya para terminar."),
        (false, false) => Some("Elige al menos una opción o escribe la tuya para continuar."),
    }
}

/// Baja la inicial salvo en siglas ("CRM") para insertar un texto dentro de una frase.
fn bajar_inicial(t: &str) -> String {
    let mut letras = t.chars();
    match (letras.next(), letras.next()) {
        (Some(a), Some(b)) if a.is_uppercase() && !b.is_uppercase() => {
            a.to_lowercase().chain(t.chars().skip(1)).collect()
        }
        _ => t.to_string(),
    }
}

/// Minúsculas sin tildes, para comparar nombres.
fn sin_tildes(t: &str) -> String {
    t.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            otro => otro,
        })
        .collect()
}

/// Nombre y detalle de una fuente tal como la describe el material (CONCEPTO v2, Fuentes).
pub(super) fn info_fuente(fuente: Fuente) -> (&'static str, &'static str) {
    match fuente {
        Fuente::Gmail => (
            "Gmail",
            "ventas@andina.co y laura@andina.co, 12.480 correos",
        ),
        Fuente::Drive => (
            "Google Drive",
            "Ventas, Finanzas, Legal y Personas, 1.204 archivos",
        ),
        Fuente::WhatsApp => ("WhatsApp", "Grupos de clientes y de bodega"),
        Fuente::Slack => ("Slack", "#ventas, #bodega y #general"),
        Fuente::Calendar => ("Google Calendar", "Calendarios de Laura y del comité"),
        Fuente::Reunion => ("Reuniones", "186 reuniones transcritas"),
        Fuente::Zoom => ("Zoom", "Celia escucha tus reuniones y deja el acta"),
    }
}

/// La conexión de una fuente como cita, para mostrarla con ChipFuente.
pub(super) fn cita_de_fuente(fuente: Fuente) -> Cita {
    let (nombre, detalle) = info_fuente(fuente);
    // Zoom es la única que conecta Sofía; las demás ya las conectó Laura.
    let quien = if fuente == Fuente::Zoom {
        "ti"
    } else {
        "Laura"
    };
    Cita {
        registro_id: format!("conexion-{nombre}")
            .to_lowercase()
            .replace(' ', "-"),
        fuente,
        ubicacion: format!("{nombre}, conectado por {quien}"),
        detalle: detalle.to_string(),
    }
}

/// "a", "a y b", "a, b y c". Con `bajar`, los elementos después del primero empiezan en minúscula
/// (salvo siglas) porque cerebro inserta la frase dentro de otra. Sin `bajar` se respetan (nombres).
pub(super) fn unir_frase(items: &[String], bajar: bool) -> String {
    let partes: Vec<String> = items
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if i == 0 || !bajar {
                t.clone()
            } else {
                bajar_inicial(t)
            }
        })
        .collect();
    match partes.split_last() {
        None => String::new(),
        Some((ultimo, [])) => ultimo.clone(),
        Some((ultimo, resto)) => format!("{} y {}", resto.join(", "), ultimo),
    }
}

/// Lo que se guarda de una pregunta: las opciones elegidas más lo escrito, como una frase.
pub(super) fn texto_respuesta(seleccion: &[String], libre: &str, bajar: bool) -> String {
    let libre = libre.trim().trim_end_matches('.').trim();
    let mut items: Vec<String> = seleccion.to_vec();
    if !libre.is_empty() {
        items.push(libre.to_string());
    }
    unir_frase(&items, bajar)
}

/// Lista nueva con `item` agregado si no estaba, o quitado si estaba.
pub(super) fn alternar<T: Clone + PartialEq>(lista: &[T], item: T) -> Vec<T> {
    if lista.contains(&item) {
        return lista.iter().filter(|x| **x != item).cloned().collect();
    }
    lista.iter().cloned().chain(std::iter::once(item)).collect()
}

/// Fuentes nuevas que Celia empieza a leer al terminar la pregunta `pregunta`.
pub(super) fn fuentes_al_responder(pregunta: u8) -> Vec<Fuente> {
    match pregunta {
        1 => vec![Fuente::Gmail, Fuente::Drive],
        2 => vec![
            Fuente::WhatsApp,
            Fuente::Slack,
            Fuente::Calendar,
            Fuente::Reunion,
        ],
        _ => Vec::new(),
    }
}

/// Une dos listas de fuentes sin repetir; el resultado sigue el orden canónico de fuentes.
pub(super) fn unir_fuentes(actuales: &[Fuente], nuevas: &[Fuente]) -> Vec<Fuente> {
    const ORDEN: [Fuente; 7] = [
        Fuente::Gmail,
        Fuente::Drive,
        Fuente::WhatsApp,
        Fuente::Slack,
        Fuente::Calendar,
        Fuente::Reunion,
        Fuente::Zoom,
    ];
    ORDEN
        .iter()
        .copied()
        .filter(|f| actuales.contains(f) || nuevas.contains(f))
        .collect()
}

/// Porcentaje de avance: `paso` es la pregunta que se muestra (0 a 4); 5 es terminado.
pub(super) fn porcentaje(paso: usize) -> u32 {
    (paso.min(TOTAL_PREGUNTAS) * 100 / TOTAL_PREGUNTAS) as u32
}

/// Dónde arranca la entrevista según lo que ya hay guardado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Arranque {
    /// Índice (0 a 4) de la pregunta que se muestra.
    Pregunta(usize),
    /// Las cinco ya tienen respuesta: se muestra el cierre.
    Terminado,
}

/// True si la pregunta de ese índice (0 a 4) ya tiene respuesta, aunque se haya saltado.
fn esta_respondida(respuestas: &[RespuestaEntrevista], indice: usize) -> bool {
    respuestas
        .iter()
        .any(|r| usize::from(r.pregunta) == indice + 1)
}

/// La primera pregunta sin responder desde el índice `desde`, o terminado si no queda ninguna.
pub(super) fn siguiente_sin_responder(
    respuestas: &[RespuestaEntrevista],
    desde: usize,
) -> Arranque {
    (desde..TOTAL_PREGUNTAS)
        .find(|i| !esta_respondida(respuestas, *i))
        .map_or(Arranque::Terminado, Arranque::Pregunta)
}

/// Dónde retoma la entrevista quien vuelve (recarga o Atrás): la primera sin responder.
pub(super) fn arranque(respuestas: &[RespuestaEntrevista]) -> Arranque {
    siguiente_sin_responder(respuestas, 0)
}

/// El paso de la vista para un arranque: el índice de la pregunta, o 5 si ya terminó.
pub(super) fn paso_de(arranque: Arranque) -> usize {
    match arranque {
        Arranque::Pregunta(i) => i,
        Arranque::Terminado => TOTAL_PREGUNTAS,
    }
}

/// Solo se borra lo guardado cuando no hay ninguna respuesta (o desde "Cambiar mis respuestas").
pub(super) fn debe_empezar_limpio(respuestas: &[RespuestaEntrevista]) -> bool {
    respuestas.is_empty()
}

/// Lista nueva con la respuesta de `pregunta` reemplazada (nunca duplica y queda en orden de
/// pregunta). Una pregunta saltada queda anotada con texto vacío: así se sabe que ya pasó por ahí.
pub(super) fn registrar_respuesta(
    actuales: &[RespuestaEntrevista],
    pregunta: u8,
    texto: &str,
) -> Vec<RespuestaEntrevista> {
    let mut nuevas: Vec<RespuestaEntrevista> = actuales
        .iter()
        .filter(|r| r.pregunta != pregunta)
        .cloned()
        .chain(std::iter::once(RespuestaEntrevista {
            pregunta,
            texto: texto.trim().to_string(),
        }))
        .collect();
    nuevas.sort_by_key(|r| r.pregunta);
    nuevas
}

/// "Lo que ya sé de ti" reconstruido de lo guardado, en orden de pregunta.
pub(super) fn historial_guardado(
    respuestas: &[RespuestaEntrevista],
    gente: &[String],
    fuentes: &[Fuente],
) -> Vec<(&'static str, String)> {
    (0..TOTAL_PREGUNTAS)
        .filter_map(|i| {
            let r = respuestas
                .iter()
                .find(|r| usize::from(r.pregunta) == i + 1)?;
            let p = pregunta(i, gente);
            Some((p.etiqueta, resumen_respuesta(p.entrada, &r.texto, fuentes)))
        })
        .collect()
}

/// Opciones rápidas de la pregunta 2: las personas de Andina que no son Sofía, con su puesto.
pub(super) fn opciones_gente(c: &Corpus) -> Vec<String> {
    c.personas
        .iter()
        .filter(|p| p.id != ID_SOFIA)
        .map(|p| format!("{} ({})", p.nombre, bajar_inicial(&p.rol)))
        .collect()
}

/// Personas del corpus que el texto menciona por nombre (sin importar tildes ni mayúsculas).
pub(super) fn personas_mencionadas<'a>(texto: &str, personas: &'a [Persona]) -> Vec<&'a Persona> {
    let palabras: Vec<String> = sin_tildes(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    personas
        .iter()
        .filter(|p| p.id != ID_SOFIA && palabras.contains(&sin_tildes(&p.nombre)))
        .collect()
}

/// Una cita real del corpus para mostrar de dónde sale lo que se sabe de esa persona.
pub(super) fn cita_de_persona(c: &Corpus, persona_id: &str) -> Option<Cita> {
    c.registros
        .iter()
        .filter(|r| r.autor_id == persona_id)
        .max_by_key(|r| r.fecha)
        .map(|r| Cita {
            registro_id: r.id.clone(),
            fuente: r.fuente,
            ubicacion: r.ubicacion.clone(),
            detalle: r.titulo.clone(),
        })
}

/// Cómo responde Sofía a una pregunta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Entrada {
    /// Opciones rápidas (se pueden elegir varias) y texto libre.
    Opciones,
    /// Interruptores de fuentes (solo la pregunta 3) y texto libre.
    Fuentes,
}

/// Una pregunta de Celia. `indice` va de 0 a 4; el número que ve cerebro es indice + 1.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pregunta {
    pub numero: u8,
    pub etiqueta: &'static str,
    pub titulo: &'static str,
    pub ayuda: &'static str,
    pub libre: &'static str,
    pub pensando: &'static str,
    pub entrada: Entrada,
    pub opciones: Vec<String>,
    /// Si la frase guardada baja la inicial de lo que sigue al primero (no con nombres propios).
    pub bajar: bool,
}

/// Lo que Celia contesta tras una respuesta: una frase y las fuentes que lo respaldan.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Reaccion {
    pub texto: String,
    pub citas: Vec<Cita>,
}

fn opciones(textos: &[&str]) -> Vec<String> {
    textos.iter().map(|t| t.to_string()).collect()
}

/// Las cinco preguntas de CONCEPTO v2 (O2). `gente` son las opciones de la pregunta 2.
pub(super) fn pregunta(indice: usize, gente: &[String]) -> Pregunta {
    let base = Pregunta {
        numero: 0,
        etiqueta: "",
        titulo: "",
        ayuda: "",
        libre: "",
        pensando: "",
        entrada: Entrada::Opciones,
        opciones: Vec::new(),
        bajar: true,
    };
    match indice {
        0 => Pregunta {
            numero: 1,
            etiqueta: "Lo que decides",
            titulo: "¿Qué decides más seguido en tu día?",
            ayuda: "Elige lo que aplique o cuéntamelo con tus palabras.",
            libre: "Otra cosa que decides",
            pensando: "Celia mira tus correos y la carpeta Ventas",
            opciones: opciones(&[
                "Precios y descuentos",
                "Seguimiento de clientes",
                "Visitas a clientes",
                "Metas del equipo",
            ]),
            ..base
        },
        1 => Pregunta {
            numero: 2,
            etiqueta: "Con quién trabajas",
            titulo: "¿Con quién trabajas más?",
            ayuda: "Los busco en el espacio de Andina.",
            libre: "Alguien más",
            pensando: "Celia busca a esa gente en Slack y WhatsApp",
            opciones: gente.to_vec(),
            bajar: false,
            ..base
        },
        2 => Pregunta {
            numero: 3,
            etiqueta: "Tus fuentes",
            titulo: "Laura ya conectó esto. ¿Qué usas tú?",
            ayuda: "Deja encendido lo que usas. Zoom sigue sin conectar.",
            libre: "Otra herramienta que uses",
            pensando: "Celia confirma tus fuentes",
            entrada: Entrada::Fuentes,
            ..base
        },
        3 => Pregunta {
            numero: 4,
            etiqueta: "Lo que te quita tiempo",
            titulo: "¿Qué te quita más tiempo?",
            ayuda: "Es lo primero que voy a ordenar contigo.",
            libre: "Otra cosa que te quita tiempo",
            pensando: "Celia anota tus prioridades",
            opciones: opciones(&[
                "Perseguir respuestas",
                "Preparar visitas",
                "Pedir aprobaciones de descuento",
                "Buscar precios",
            ]),
            ..base
        },
        _ => Pregunta {
            numero: 5,
            etiqueta: "Lo que queda en ventas",
            titulo: "¿Qué no debe ver nadie fuera de ventas?",
            ayuda: "Amanita revisa los permisos y deja registro de todo.",
            libre: "Algo más que deba quedar privado",
            pensando: "Celia arma tu mapa",
            opciones: opciones(&[
                "Descuentos que pacto con clientes",
                "Notas de mis visitas",
                "Mis metas y negociaciones",
                "Precios antes de publicarlos",
            ]),
            ..base
        },
    }
}

/// Celia contesta a lo que Sofía acaba de decir. `texto` vacío significa que saltó la pregunta.
/// `fuentes` son las que quedan conectadas después de responder.
pub(super) fn reaccion(c: &Corpus, numero: u8, texto: &str, fuentes: &[Fuente]) -> Reaccion {
    let sin_citas = |texto: &str| Reaccion {
        texto: texto.to_string(),
        citas: Vec::new(),
    };
    let saltada = texto.trim().is_empty();
    if saltada && numero != 3 {
        return sin_citas("Sin problema, la saltamos. Sigo con lo que ya sé.");
    }
    match numero {
        1 => Reaccion {
            texto: "Anotado. Empiezo por tus correos y la carpeta Ventas de Drive.".to_string(),
            citas: vec![cita_de_fuente(Fuente::Gmail), cita_de_fuente(Fuente::Drive)],
        },
        2 => {
            let halladas = personas_mencionadas(texto, &c.personas);
            if halladas.is_empty() {
                return sin_citas("Anotado. Busco a esa gente en Slack, WhatsApp y las reuniones.");
            }
            let nombres: Vec<String> = halladas.iter().map(|p| p.nombre.clone()).collect();
            Reaccion {
                texto: format!(
                    "Ya ubiqué a {} en el espacio de Andina. Veo cómo se hablan en Slack, WhatsApp y las reuniones.",
                    unir_frase(&nombres, false)
                ),
                citas: halladas
                    .iter()
                    .filter_map(|p| cita_de_persona(c, &p.id))
                    .collect(),
            }
        }
        3 => {
            let cuantas = fuentes.len();
            let mut frase = match cuantas {
                0 => {
                    "Entendido, por ahora no leo ninguna fuente. Puedes encenderlas cuando quieras."
                        .to_string()
                }
                1 => "Listo, leo 1 fuente.".to_string(),
                n => format!("Listo, leo {n} fuentes."),
            };
            if fuentes.contains(&Fuente::Zoom) {
                frase.push_str(" Zoom escuchará tus reuniones y dejará el acta.");
            }
            if !saltada {
                frase.push_str(" También anoto lo que sumaste.");
            }
            sin_citas(&frase)
        }
        4 => sin_citas("Anotado. Eso es lo primero que voy a quitarte de encima."),
        _ => sin_citas("Anotado. Amanita lo cuida y nada sale de ventas sin tu sí."),
    }
}

/// Cómo se ve lo que Sofía respondió, en su burbuja y en "Lo que ya sé de ti".
pub(super) fn resumen_respuesta(entrada: Entrada, texto: &str, fuentes: &[Fuente]) -> String {
    let texto = texto.trim();
    match entrada {
        Entrada::Opciones if texto.is_empty() => "La saltaste".to_string(),
        Entrada::Opciones => texto.to_string(),
        Entrada::Fuentes => {
            let nombres: Vec<String> = fuentes
                .iter()
                .map(|f| info_fuente(*f).0.to_string())
                .collect();
            let base = if nombres.is_empty() {
                "Ninguna fuente por ahora".to_string()
            } else {
                unir_frase(&nombres, false)
            };
            if texto.is_empty() {
                base
            } else {
                format!("{base}. Además: {texto}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_nombre_de_cada_fuente_empieza_por_lo_que_se_lee() {
        // WCAG 2.5.3: quien maneja por voz dice lo que ve ("La uso") y el botón responde.
        assert_eq!(nombre_opcion_fuente("Gmail", true), "La uso: Gmail");
        assert_eq!(nombre_opcion_fuente("Gmail", false), "No la uso: Gmail");
        for activa in [true, false] {
            assert!(nombre_opcion_fuente("Drive", activa).starts_with(texto_opcion_fuente(activa)));
        }
    }
    use memoria::fecha::HOY;
    use memoria::model::{Area, Registro};

    const RAYA: char = '\u{2014}';

    fn s(t: &str) -> String {
        t.to_string()
    }

    fn resp(n: u8, t: &str) -> RespuestaEntrevista {
        RespuestaEntrevista {
            pregunta: n,
            texto: s(t),
        }
    }

    fn persona(id: &str, nombre: &str, rol: &str, area: Area) -> Persona {
        Persona {
            id: s(id),
            nombre: s(nombre),
            rol: s(rol),
            area,
        }
    }

    fn corpus_de_prueba() -> Corpus {
        Corpus {
            empresa: s("Andina Alimentos"),
            personas: vec![
                persona("laura", "Laura", "Fundadora", Area::Direccion),
                persona("sofia", "Sofía", "Jefa de ventas", Area::Ventas),
                persona("martin", "Martín", "Finanzas", Area::Finanzas),
                persona("diego", "Diego", "Operaciones", Area::Operaciones),
            ],
            clientes: vec![],
            registros: vec![Registro {
                id: s("r1"),
                fuente: Fuente::Slack,
                area: Area::Operaciones,
                fecha: HOY,
                autor_id: s("diego"),
                cliente_id: None,
                titulo: s("Entrega"),
                cuerpo: s("Sale el martes"),
                ubicacion: s("Slack > #bodega"),
                etiquetas: vec![],
            }],
            facturas: vec![],
            pedidos: vec![],
            decisiones: vec![],
            documentos: vec![],
        }
    }

    #[test]
    fn unir_frase_usa_comas_y_una_y_final() {
        assert_eq!(unir_frase(&[], true), "");
        assert_eq!(unir_frase(&[s("Precios")], true), "Precios");
        assert_eq!(
            unir_frase(&[s("Precios"), s("Metas")], true),
            "Precios y metas"
        );
        assert_eq!(
            unir_frase(&[s("Precios"), s("Visitas"), s("Metas del equipo")], true),
            "Precios, visitas y metas del equipo"
        );
    }

    #[test]
    fn unir_frase_conserva_las_siglas_y_no_toca_el_primero() {
        assert_eq!(
            unir_frase(&[s("precios"), s("CRM"), s("Zoom")], true),
            "precios, CRM y zoom"
        );
        assert_eq!(
            unir_frase(&[s("Laura (fundadora)"), s("Martín (finanzas)")], false),
            "Laura (fundadora) y Martín (finanzas)",
            "los nombres propios conservan la mayúscula"
        );
    }

    #[test]
    fn texto_respuesta_suma_opciones_y_texto_libre() {
        let sel = vec![s("Perseguir respuestas"), s("Preparar visitas")];
        assert_eq!(
            texto_respuesta(&sel, "  buscar precios. ", true),
            "Perseguir respuestas, preparar visitas y buscar precios"
        );
        assert_eq!(
            texto_respuesta(&[], "Cerrar hoteles.", true),
            "Cerrar hoteles"
        );
        assert_eq!(texto_respuesta(&[], "   ", true), "");
    }

    #[test]
    fn registrar_respuesta_reemplaza_sin_duplicar_y_ordena() {
        let antes = vec![resp(1, "Precios"), resp(3, "Una hoja")];
        let despues = registrar_respuesta(&antes, 2, "Martín y Diego");
        assert_eq!(
            despues.iter().map(|r| r.pregunta).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        let otra_vez = registrar_respuesta(&despues, 2, "Solo Laura");
        assert_eq!(otra_vez.len(), 3);
        assert_eq!(otra_vez[1].texto, "Solo Laura");
        assert_eq!(antes.len(), 2, "la lista original no cambia");
        assert_eq!(despues[1].texto, "Martín y Diego", "la anterior tampoco");
    }

    #[test]
    fn alternar_agrega_y_quita_sin_mutar() {
        let base = vec![Fuente::Gmail];
        let con_drive = alternar(&base, Fuente::Drive);
        assert_eq!(con_drive, vec![Fuente::Gmail, Fuente::Drive]);
        assert_eq!(alternar(&con_drive, Fuente::Gmail), vec![Fuente::Drive]);
        assert_eq!(base, vec![Fuente::Gmail]);
    }

    #[test]
    fn las_fuentes_crecen_pregunta_a_pregunta_hasta_las_seis_de_laura() {
        let mut vistas: Vec<Fuente> = Vec::new();
        assert!(fuentes_al_responder(1).len() < FUENTES_DE_LAURA.len());
        for p in 1..=2u8 {
            vistas = unir_fuentes(&vistas, &fuentes_al_responder(p));
        }
        assert_eq!(vistas, FUENTES_DE_LAURA.to_vec());
        assert!(fuentes_al_responder(4).is_empty());
        assert!(!vistas.contains(&Fuente::Zoom), "Zoom queda sin conectar");
    }

    #[test]
    fn unir_fuentes_no_repite_y_sigue_el_orden_canonico() {
        let r = unir_fuentes(
            &[Fuente::Slack, Fuente::Gmail],
            &[Fuente::Gmail, Fuente::Drive],
        );
        assert_eq!(r, vec![Fuente::Gmail, Fuente::Drive, Fuente::Slack]);
        let con_zoom = unir_fuentes(&[Fuente::Zoom, Fuente::Gmail], &[]);
        assert_eq!(con_zoom, vec![Fuente::Gmail, Fuente::Zoom]);
    }

    #[test]
    fn el_porcentaje_va_de_cero_a_cien() {
        assert_eq!(porcentaje(0), 0);
        assert_eq!(porcentaje(2), 40);
        assert_eq!(porcentaje(TOTAL_PREGUNTAS), 100);
        assert_eq!(porcentaje(99), 100);
    }

    #[test]
    fn las_opciones_de_gente_excluyen_a_sofia_y_traen_el_puesto() {
        let o = opciones_gente(&corpus_de_prueba());
        assert_eq!(
            o,
            vec![
                s("Laura (fundadora)"),
                s("Martín (finanzas)"),
                s("Diego (operaciones)")
            ]
        );
    }

    #[test]
    fn personas_mencionadas_ignora_tildes_y_mayusculas() {
        let c = corpus_de_prueba();
        let n: Vec<&str> = personas_mencionadas("con MARTIN y diego, a veces laura", &c.personas)
            .iter()
            .map(|p| p.nombre.as_str())
            .collect();
        assert_eq!(n, vec!["Laura", "Martín", "Diego"]);
        assert!(personas_mencionadas("con nadie", &c.personas).is_empty());
        assert!(
            personas_mencionadas("Sofía", &c.personas).is_empty(),
            "Sofía es quien responde"
        );
    }

    #[test]
    fn la_cita_de_una_persona_sale_de_un_registro_real() {
        let c = corpus_de_prueba();
        let cita = cita_de_persona(&c, "diego").expect("Diego tiene un registro");
        assert_eq!(cita.registro_id, "r1");
        assert_eq!(cita.fuente, Fuente::Slack);
        assert_eq!(cita.ubicacion, "Slack > #bodega");
        assert!(cita_de_persona(&c, "laura").is_none());
    }

    #[test]
    fn toda_fuente_de_laura_tiene_nombre_y_cita_con_su_fuente() {
        for f in FUENTES_DE_LAURA.iter().copied().chain([Fuente::Zoom]) {
            let (nombre, detalle) = info_fuente(f);
            assert!(!nombre.is_empty() && !detalle.is_empty());
            let cita = cita_de_fuente(f);
            assert_eq!(cita.fuente, f);
            assert!(cita.ubicacion.contains(nombre));
        }
    }

    #[test]
    fn lo_que_se_guarda_llega_a_los_archivos_del_cerebro() {
        let c = memoria::corpus::andina();
        let g = opciones_gente(&c);
        let mut guardadas: Vec<RespuestaEntrevista> = Vec::new();
        let textos = [
            (
                1u8,
                texto_respuesta(
                    &[s("Precios y descuentos"), s("Metas del equipo")],
                    "",
                    true,
                ),
            ),
            (2, texto_respuesta(&[g[1].clone(), g[2].clone()], "", false)),
            (
                3,
                texto_respuesta(&[], "una hoja de cálculo de metas", true),
            ),
            (
                4,
                texto_respuesta(&[s("Perseguir respuestas")], "buscar precios", true),
            ),
            (5, texto_respuesta(&[s("Notas de mis visitas")], "", true)),
        ];
        for (n, t) in &textos {
            guardadas = registrar_respuesta(&guardadas, *n, t);
        }
        let pares: Vec<(u8, String)> = guardadas
            .iter()
            .map(|r| (r.pregunta, r.texto.clone()))
            .collect();
        let reglas = memoria::permisos::reglas_propuestas();
        let archivos =
            memoria::cerebro::archivos_onboarding(&c, &pares, &FUENTES_DE_LAURA, &reglas, HOY);
        let todo = archivos
            .iter()
            .map(|a| a.contenido.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            todo.contains("precios y descuentos y metas del equipo"),
            "decide"
        );
        assert!(
            todo.contains("perseguir respuestas y buscar precios"),
            "tiempo"
        );
        assert!(todo.contains("notas de mis visitas"), "privado");
        assert!(
            todo.contains("una hoja de cálculo de metas"),
            "fuentes extra"
        );
        assert!(todo.contains("Martín") && todo.contains("Diego"), "gente");
        assert!(!todo.contains(RAYA));
    }

    #[test]
    fn el_desplazamiento_es_suave_salvo_con_movimiento_reducido() {
        assert_eq!(comportamiento_scroll(false), ScrollBehavior::Smooth);
        assert_eq!(comportamiento_scroll(true), ScrollBehavior::Auto);
    }

    #[test]
    fn la_cita_de_zoom_dice_que_la_conecto_sofia_y_no_laura() {
        assert!(
            cita_de_fuente(Fuente::Zoom)
                .ubicacion
                .ends_with("conectado por ti")
        );
        assert!(
            cita_de_fuente(Fuente::Gmail)
                .ubicacion
                .ends_with("conectado por Laura")
        );
    }

    #[test]
    fn los_textos_fijos_no_tienen_raya_larga() {
        for f in FUENTES_DE_LAURA.iter().copied().chain([Fuente::Zoom]) {
            let (n, d) = info_fuente(f);
            assert!(!n.contains(RAYA) && !d.contains(RAYA));
        }
    }
    fn gente_de_prueba() -> Vec<String> {
        opciones_gente(&corpus_de_prueba())
    }

    #[test]
    fn hay_cinco_preguntas_en_orden_y_solo_la_tercera_es_de_fuentes() {
        let g = gente_de_prueba();
        let todas: Vec<Pregunta> = (0..TOTAL_PREGUNTAS).map(|i| pregunta(i, &g)).collect();
        assert_eq!(
            todas.iter().map(|p| p.numero).collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5]
        );
        for p in &todas {
            assert_eq!(p.entrada == Entrada::Fuentes, p.numero == 3);
            assert!(p.titulo.starts_with('¿') || p.numero == 3, "{}", p.titulo);
            assert!(!p.ayuda.is_empty() && !p.libre.is_empty() && !p.pensando.is_empty());
        }
        assert_eq!(
            todas[1].opciones, g,
            "la pregunta 2 usa a la gente del corpus"
        );
        assert!(!todas[1].bajar, "los nombres propios no bajan la inicial");
        assert!(todas[0].opciones.len() >= 4 && todas[3].opciones.len() >= 4);
    }

    #[test]
    fn el_campo_libre_de_fuentes_cabe_en_un_telefono_de_390_px() {
        // El placeholder largo se cortaba con puntos suspensivos en 390 px.
        let p = pregunta(2, &gente_de_prueba());
        assert_eq!(p.libre, "Otra herramienta que uses");
        assert!(p.libre.chars().count() <= 30, "{}", p.libre);
    }

    #[test]
    fn los_textos_de_las_preguntas_no_tienen_raya_larga() {
        for i in 0..TOTAL_PREGUNTAS {
            let p = pregunta(i, &gente_de_prueba());
            let todo = [p.etiqueta, p.titulo, p.ayuda, p.libre, p.pensando].join(" ");
            let todo = [todo, p.opciones.join(" ")].join(" ");
            assert!(!todo.contains(RAYA), "pregunta {}", p.numero);
        }
    }

    #[test]
    fn celia_nombra_a_la_gente_que_ubico_y_cita_donde_la_vio() {
        let c = corpus_de_prueba();
        let r = reaccion(&c, 2, "Martín (finanzas) y Diego (operaciones)", &[]);
        assert!(r.texto.contains("Martín y Diego"), "{}", r.texto);
        assert_eq!(
            r.citas.len(),
            1,
            "solo Diego tiene un registro en la prueba"
        );
        assert_eq!(r.citas[0].ubicacion, "Slack > #bodega");
    }

    #[test]
    fn celia_dice_lo_que_hace_con_las_fuentes_y_con_zoom() {
        let c = corpus_de_prueba();
        let r1 = reaccion(
            &c,
            1,
            "Precios y descuentos",
            &[Fuente::Gmail, Fuente::Drive],
        );
        assert_eq!(r1.citas.len(), 2);
        let sin = reaccion(&c, 3, "", &FUENTES_DE_LAURA);
        assert!(sin.texto.contains("6 fuentes"), "{}", sin.texto);
        assert!(!sin.texto.contains("Zoom"));
        let con_zoom: Vec<Fuente> = FUENTES_DE_LAURA
            .iter()
            .copied()
            .chain([Fuente::Zoom])
            .collect();
        let r = reaccion(&c, 3, "", &con_zoom);
        assert!(
            r.texto.contains("7 fuentes") && r.texto.contains("Zoom"),
            "{}",
            r.texto
        );
        let ninguna = reaccion(&c, 3, "", &[]);
        assert!(ninguna.texto.contains("ninguna"), "{}", ninguna.texto);
    }

    #[test]
    fn el_resumen_dice_que_se_salto_o_lista_las_fuentes() {
        assert_eq!(
            resumen_respuesta(Entrada::Opciones, "  ", &[]),
            "La saltaste"
        );
        assert_eq!(
            resumen_respuesta(Entrada::Opciones, "Precios", &[]),
            "Precios"
        );
        let f = [Fuente::Gmail, Fuente::Zoom];
        assert_eq!(resumen_respuesta(Entrada::Fuentes, "", &f), "Gmail y Zoom");
        assert_eq!(
            resumen_respuesta(Entrada::Fuentes, "Una hoja", &[Fuente::Drive]),
            "Google Drive. Además: Una hoja"
        );
        assert_eq!(
            resumen_respuesta(Entrada::Fuentes, "", &[]),
            "Ninguna fuente por ahora"
        );
    }

    #[test]
    fn saltar_una_pregunta_tiene_respuesta_amable_y_sin_rayas() {
        let c = corpus_de_prueba();
        for n in [1u8, 2, 4, 5] {
            let r = reaccion(&c, n, "", &[]);
            assert!(r.texto.contains("Sin problema"), "{}", r.texto);
        }
        for n in 1..=5u8 {
            for t in ["", "Algo", "Martín"] {
                assert!(!reaccion(&c, n, t, &FUENTES_DE_LAURA).texto.contains(RAYA));
            }
        }
    }
}

fn alternar_fuente(estado: EstadoApp, fuente: Fuente) {
    let nuevas = estado
        .fuentes_conectadas
        .with(|l| unir_fuentes(&alternar(l, fuente), &[]));
    estado.fuentes_conectadas.set(nuevas);
}

/// Lo que se lee en el botón de cada fuente de la pregunta 3.
fn texto_opcion_fuente(activa: bool) -> &'static str {
    if activa { "La uso" } else { "No la uso" }
}

/// Nombre accesible del botón: empieza por lo que se lee y sigue con la fuente. El texto ya dice
/// el estado, así que el botón no lleva además aria-pressed.
fn nombre_opcion_fuente(nombre: &str, activa: bool) -> String {
    format!("{}: {nombre}", texto_opcion_fuente(activa))
}

/// Subtítulo de la fila de Zoom según su estado, para que nunca contradiga al botón.
fn subtitulo_zoom(conectado: bool) -> &'static str {
    if conectado {
        "Conectada. Celia escuchará tus reuniones y dejará el acta."
    } else {
        "Aún sin conectar. Celia escucharía tus reuniones y dejaría el acta."
    }
}

/// Pregunta 3: una fila por fuente de Laura y Zoom al final, con "Conectar Zoom".
fn filas_fuentes(estado: EstadoApp) -> impl IntoView {
    let filas = FUENTES_DE_LAURA
        .iter()
        .map(|&fuente| {
            let (nombre, detalle) = info_fuente(fuente);
            let activa = move || estado.fuentes_conectadas.with(|l| l.contains(&fuente));
            view! {
                <Fila titulo=nombre.to_string() subtitulo=detalle.to_string()>
                    <button
                        type="button"
                        class="opcion"
                        style=ALTO_TACTIL
                        data-activa=move || activa().to_string()
                        aria-label=move || nombre_opcion_fuente(nombre, activa())
                        on:click=move |_| alternar_fuente(estado, fuente)
                    >
                        {move || texto_opcion_fuente(activa())}
                    </button>
                </Fila>
            }
        })
        .collect_view();
    let zoom = move || {
        estado
            .fuentes_conectadas
            .with(|l| l.contains(&Fuente::Zoom))
    };
    let conectar_ref = NodeRef::<html::Button>::new();
    let quitar_ref = NodeRef::<html::Button>::new();
    // Tras cambiar el estado el botón pulsado sale del DOM: el foco pasa al botón que lo reemplaza.
    let al_conectar = move |_| {
        alternar_fuente(estado, Fuente::Zoom);
        set_timeout(
            move || {
                if let Some(boton) = quitar_ref.try_get_untracked().flatten() {
                    enfocar_sin_saltar(&boton);
                }
            },
            Duration::from_millis(10),
        );
    };
    let al_quitar = move |_| {
        alternar_fuente(estado, Fuente::Zoom);
        set_timeout(
            move || {
                if let Some(boton) = conectar_ref.try_get_untracked().flatten() {
                    enfocar_sin_saltar(&boton);
                }
            },
            Duration::from_millis(10),
        );
    };
    view! {
        <div role="group" aria-label="Fuentes que Laura conectó">
            {filas}
            {move || {
                let conectado = zoom();
                view! {
                    <Fila titulo="Zoom".to_string() subtitulo=subtitulo_zoom(conectado).to_string()>
                        {if conectado {
                            view! {
                                <span class="fila-h">
                                    <Estado texto="Conectado".to_string() tono=Tono::Bien />
                                    <button
                                        type="button"
                                        class="boton boton-fantasma"
                                        style=ALTO_TACTIL
                                        aria-label="Quitar Zoom"
                                        node_ref=quitar_ref
                                        on:click=al_quitar
                                    >
                                        "Quitar"
                                    </button>
                                </span>
                            }
                            .into_any()
                        } else {
                            view! {
                                <button
                                    type="button"
                                    class="boton boton-secundario"
                                    style=ALTO_TACTIL
                                    node_ref=conectar_ref
                                    on:click=al_conectar
                                >
                                    "Conectar Zoom"
                                </button>
                            }
                            .into_any()
                        }}
                    </Fila>
                }
            }}
        </div>
    }
}

/// Opciones rápidas (se pueden elegir varias) de una pregunta.
fn chips_opciones(opciones: Vec<String>, seleccion: RwSignal<Vec<String>>) -> impl IntoView {
    let chips = opciones
        .into_iter()
        .map(|texto| {
            let marcada = {
                let texto = texto.clone();
                move || seleccion.with(|s| s.contains(&texto))
            };
            let alternar_esta = {
                let texto = texto.clone();
                move |_| seleccion.set(seleccion.with(|s| alternar(s, texto.clone())))
            };
            view! {
                <button
                    type="button"
                    class="opcion"
                    style=ALTO_TACTIL
                    aria-pressed=move || marcada().to_string()
                    on:click=alternar_esta
                >
                    {texto}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="opciones" role="group" aria-label="Opciones rápidas">
            {chips}
        </div>
    }
}

/// La pregunta de Celia con sus opciones, el campo libre y los botones.
fn tarjeta_pregunta(
    p: Pregunta,
    estado: EstadoApp,
    seleccion: RwSignal<Vec<String>>,
    libre: RwSignal<String>,
    enviar: Callback<bool>,
    titulo_ref: NodeRef<html::H2>,
) -> impl IntoView {
    let es_fuentes = p.entrada == Entrada::Fuentes;
    let es_ultima = usize::from(p.numero) == TOTAL_PREGUNTAS;
    let puede = move || {
        es_fuentes || seleccion.with(|s| !s.is_empty()) || libre.with(|t| !t.trim().is_empty())
    };
    let cuerpo = if es_fuentes {
        filas_fuentes(estado).into_any()
    } else {
        chips_opciones(p.opciones.clone(), seleccion).into_any()
    };
    let saltar = Callback::new(move |()| enviar.run(true));
    let ayuda = move || {
        let zoom_listo = estado
            .fuentes_conectadas
            .with(|l| l.contains(&Fuente::Zoom));
        if es_fuentes && zoom_listo {
            "Deja encendido lo que usas. Zoom ya está conectado.".to_string()
        } else {
            p.ayuda.to_string()
        }
    };
    view! {
        <Tarjeta>
            <form
                class="pila"
                on:submit=move |ev: ev::SubmitEvent| {
                    ev.prevent_default();
                    if puede() {
                        enviar.run(false);
                    }
                }
            >
                <div class="fila-h">
                    <Avatar nombre="Celia".to_string() agente=true />
                    <span class="etiqueta">
                        {format!("Celia, pregunta {} de {}", p.numero, TOTAL_PREGUNTAS)}
                    </span>
                </div>
                <h2 class="titulo-m" tabindex="-1" style=FOCO_TITULO node_ref=titulo_ref>
                    {p.titulo}
                </h2>
                <p class="texto-2">{ayuda}</p>
                {cuerpo}
                <div class="entrada">
                    <input
                        type="text"
                        autocomplete="off"
                        style=TEXTO_CAMPO
                        aria-label=p.libre
                        placeholder=p.libre
                        prop:value=move || libre.get()
                        on:input=move |ev| libre.set(event_target_value(&ev))
                    />
                </div>
                // En el teléfono esta zona queda pegada abajo (clase del coordinador), así
                // Continuar no se sale de la pantalla aunque la pregunta tenga muchas filas.
                // El orden en el HTML no cambia: campo, Continuar, Saltar esta, ayuda.
                <div class="acciones-fijas">
                    <div class="fila-h">
                        <button
                            type="submit"
                            class="boton boton-primario"
                            disabled=move || !puede()
                            aria-describedby=move || (!puede()).then_some("ayuda-continuar")
                        >
                            {if es_ultima { "Terminar" } else { "Continuar" }}
                        </button>
                        {(!es_fuentes)
                            .then(|| {
                                view! {
                                    <Boton
                                        texto="Saltar esta".to_string()
                                        variante=Variante::Fantasma
                                        al_hacer_clic=saltar
                                    />
                                }
                            })}
                    </div>
                    {move || {
                        ayuda_para_continuar(puede(), es_ultima)
                            .map(|t| view! { <p class="texto-3" id="ayuda-continuar">{t}</p> })
                    }}
                </div>
            </form>
        </Tarjeta>
    }
}

/// Cierre: la única acción es ver el mapa.
fn tarjeta_final(
    estado: EstadoApp,
    reiniciar: Callback<()>,
    titulo_ref: NodeRef<html::H2>,
) -> impl IntoView {
    let conectadas = estado.fuentes_conectadas.get_untracked();
    let citas: Vec<Cita> = conectadas.iter().map(|f| cita_de_fuente(*f)).collect();
    let frase = match conectadas.len() {
        0 => "No hay fuentes encendidas, así que el mapa va a estar vacío. Puedes cambiar tus respuestas."
            .to_string(),
        1 => "Leo 1 fuente de Andina. Ahora te muestro dónde vive cada dato de ventas.".to_string(),
        n => format!(
            "Leo {n} fuentes de Andina. Ahora te muestro dónde vive cada dato de ventas."
        ),
    };
    view! {
        <Tarjeta>
            <div class="fila-h">
                <Avatar nombre="Celia".to_string() agente=true />
                <span class="etiqueta">"Celia, lista"</span>
            </div>
            <h2 class="titulo-m" tabindex="-1" style=FOCO_TITULO node_ref=titulo_ref>
                "Listo, Sofía. Tu mapa está armado."
            </h2>
            <p class="texto-2">{frase}</p>
            <div class="fila-h">
                <A href="/mapa" attr:class="boton boton-primario">
                    "Ver mi mapa"
                </A>
                <Boton
                    texto="Cambiar mis respuestas".to_string()
                    variante=Variante::Fantasma
                    al_hacer_clic=reiniciar
                />
            </div>
            <DeDondeSalio citas=citas />
        </Tarjeta>
    }
}

/// Burbujas: lo que respondió Sofía y lo que contesta Celia (con sus fuentes).
fn conversacion(
    ultima_yo: RwSignal<Option<String>>,
    reaccion_ahora: RwSignal<Option<Reaccion>>,
) -> impl IntoView {
    view! {
        <div class="chat" aria-live="polite">
            {move || {
                ultima_yo
                    .get()
                    .map(|t| view! { <div class="burbuja burbuja-yo"><p class="texto">{t}</p></div> })
            }}
            {move || {
                reaccion_ahora
                    .get()
                    .map(|r| {
                        let chips = (!r.citas.is_empty())
                            .then(|| {
                                view! {
                                    <div class="fuentes">
                                        {r.citas.into_iter().map(|c| view! { <ChipFuente cita=c /> }).collect_view()}
                                    </div>
                                }
                            });
                        view! {
                            <div class="burbuja">
                                <p class="texto">{r.texto}</p>
                                {chips}
                            </div>
                        }
                    })
            }}
        </div>
    }
}

/// Columna del mapa que crece y lo que Celia ya sabe de Sofía.
fn columna_mapa(
    estado: EstadoApp,
    historial: RwSignal<Vec<(&'static str, String)>>,
) -> impl IntoView {
    let leidas = move || estado.fuentes_conectadas.with(Vec::len);
    view! {
        <div class="pila">
            <h2 class="titulo-s">"Tu mapa, en vivo"</h2>
            <MapaVivo fuentes=estado.fuentes_conectadas compacto=true />
            <p class="texto-3">
                {move || {
                    if leidas() == 0 {
                        "Todavía no leo nada. Con tu primera respuesta empiezo."
                    } else {
                        "Cada fuente que sumo aparece aquí."
                    }
                }}
            </p>
            <Show when=move || historial.with(|h| !h.is_empty())>
                <Tarjeta titulo="Lo que ya sé de ti".to_string()>
                    <div>
                        {move || {
                            historial
                                .get()
                                .into_iter()
                                .map(|(etiqueta, resumen)| {
                                    view! {
                                        <div class="fila">
                                            <div class="fila-cuerpo">
                                                <span class="fila-sub">{etiqueta}</span>
                                                <span class="fila-titulo">{resumen}</span>
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>
                </Tarjeta>
            </Show>
        </div>
    }
}

#[component]
pub fn Entrevista() -> impl IntoView {
    let estado = EstadoApp::usar();
    // Solo se borra cuando no hay nada guardado. Si ya hay respuestas (recarga o Atrás) se
    // retoma en la primera pregunta sin responder, o en el cierre si están las cinco.
    if estado.respuestas.with_untracked(|r| debe_empezar_limpio(r)) {
        estado.respuestas.set(Vec::new());
        estado.fuentes_conectadas.set(Vec::new());
    }

    let gente = estado.corpus.with_value(opciones_gente);
    let inicio = estado.respuestas.with_untracked(|r| paso_de(arranque(r)));
    let paso = RwSignal::new(inicio);
    let seleccion = RwSignal::new(Vec::<String>::new());
    let libre = RwSignal::new(String::new());
    let pensando = RwSignal::new(None::<String>);
    let ultima_yo = RwSignal::new(None::<String>);
    let reaccion_ahora = RwSignal::new(None::<Reaccion>);
    let historial = RwSignal::new(estado.respuestas.with_untracked(|r| {
        estado
            .fuentes_conectadas
            .with_untracked(|f| historial_guardado(r, &gente, f))
    }));
    let foco = RwSignal::new(0u32);
    let titulo_ref = NodeRef::<html::H2>::new();
    let tarjeta_ref = NodeRef::<html::Div>::new();
    let espera = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || {
        if let Some(Some(h)) = espera.try_get_value() {
            h.clear();
        }
    });

    // Al cambiar de pregunta el foco va al título nuevo (lector de pantalla y teclado) y la
    // tarjeta se centra en pantalla.
    Effect::new(move |_| {
        if foco.get() == 0 {
            return;
        }
        // Un tiempo de espera de cero deja que la vista nueva se pinte antes de enfocar.
        set_timeout(
            move || {
                if let Some(Some(titulo)) = titulo_ref.try_get_untracked() {
                    enfocar_sin_saltar(&titulo);
                }
                if let Some(Some(tarjeta)) = tarjeta_ref.try_get_untracked() {
                    centrar_en_pantalla(&tarjeta);
                }
            },
            Duration::ZERO,
        );
    });

    let gente_envio = gente.clone();
    let enviar = Callback::new(move |saltar: bool| {
        let indice = paso.get_untracked();
        if indice >= TOTAL_PREGUNTAS || pensando.get_untracked().is_some() {
            return;
        }
        let p = pregunta(indice, &gente_envio);
        let elegidas = if p.entrada == Entrada::Opciones {
            seleccion.get_untracked()
        } else {
            Vec::new()
        };
        let texto = if saltar {
            String::new()
        } else {
            texto_respuesta(&elegidas, &libre.get_untracked(), p.bajar)
        };
        estado
            .respuestas
            .update(|r| *r = registrar_respuesta(r, p.numero, &texto));
        estado
            .fuentes_conectadas
            .update(|f| *f = unir_fuentes(f, &fuentes_al_responder(p.numero)));
        let conectadas = estado.fuentes_conectadas.get_untracked();
        let resumen = resumen_respuesta(p.entrada, &texto, &conectadas);
        let reac = estado
            .corpus
            .with_value(|c| reaccion(c, p.numero, &texto, &conectadas));
        historial.update(|h| {
            *h = h
                .iter()
                .cloned()
                .chain(std::iter::once((p.etiqueta, resumen.clone())))
                .collect();
        });
        ultima_yo.set(Some(resumen));
        reaccion_ahora.set(None);
        seleccion.set(Vec::new());
        libre.set(String::new());
        pensando.set(Some(p.pensando.to_string()));
        // Salta lo ya respondido (si se retomó con un hueco no se repregunta lo de después).
        let siguiente = paso_de(
            estado
                .respuestas
                .with_untracked(|r| siguiente_sin_responder(r, indice + 1)),
        );
        let handle = set_timeout_with_handle(
            move || {
                pensando.try_set(None);
                reaccion_ahora.try_set(Some(reac));
                paso.try_set(siguiente);
                foco.try_update(|n| *n += 1);
            },
            Duration::from_millis(RETRASO_CELIA_MS),
        )
        .ok();
        espera.set_value(handle);
    });

    // "Cambiar mis respuestas": ahí sí se borra lo guardado y se empieza de cero.
    let reiniciar = Callback::new(move |()| {
        estado.respuestas.set(Vec::new());
        estado.fuentes_conectadas.set(Vec::new());
        paso.set(0);
        historial.set(Vec::new());
        ultima_yo.set(None);
        reaccion_ahora.set(None);
        seleccion.set(Vec::new());
        libre.set(String::new());
        foco.update(|n| *n += 1);
    });

    let porcentaje_actual = move || porcentaje(paso.get());
    let leidas = move || estado.fuentes_conectadas.with(Vec::len);

    view! {
        <Title text="Entrevista con Celia · Mycelium" />
        <AppShell>
            <Encabezado
                etiqueta="Entrevista con Celia".to_string()
                titulo="Cuéntame cómo trabajas".to_string()
            />
            <div class="dos-columnas">
                <div class="pila">
                    <div class="pila">
                        <div class="fila-h">
                            <span class="texto-3">
                                {move || format!("{} de {} respondidas", paso.get().min(TOTAL_PREGUNTAS), TOTAL_PREGUNTAS)}
                            </span>
                            <span class="espacio"></span>
                            {move || {
                                let n = leidas();
                                let tono = if n == 0 { Tono::Neutro } else { Tono::Bien };
                                let texto = match n {
                                    0 => "Celia aún no lee fuentes".to_string(),
                                    1 => "Celia lee 1 fuente".to_string(),
                                    n => format!("Celia lee {n} fuentes"),
                                };
                                view! { <Estado texto=texto tono=tono /> }
                            }}
                        </div>
                        <div
                            class="progreso"
                            role="progressbar"
                            aria-label="Avance de la entrevista"
                            aria-valuemin="0"
                            aria-valuemax="100"
                            aria-valuenow=move || porcentaje_actual().to_string()
                        >
                            <span style=move || format!("width: {}%", porcentaje_actual())></span>
                        </div>
                    </div>
                    {conversacion(ultima_yo, reaccion_ahora)}
                    {move || {
                        if let Some(texto) = pensando.get() {
                            return view! {
                                <Tarjeta>
                                    <Pensando texto=texto />
                                </Tarjeta>
                            }
                            .into_any();
                        }
                        let indice = paso.get();
                        if indice >= TOTAL_PREGUNTAS {
                            return view! {
                                <div class="entrevista-pregunta" node_ref=tarjeta_ref>
                                    {tarjeta_final(estado, reiniciar, titulo_ref)}
                                </div>
                            }
                            .into_any();
                        }
                        let p = pregunta(indice, &gente);
                        view! {
                            <div class="entrevista-pregunta" node_ref=tarjeta_ref>
                                {tarjeta_pregunta(p, estado, seleccion, libre, enviar, titulo_ref)}
                            </div>
                        }
                        .into_any()
                    }}
                </div>
                {columna_mapa(estado, historial)}
            </div>
        </AppShell>
    }
}

#[cfg(test)]
mod pruebas_a15 {
    use super::*;

    #[test]
    fn la_tarjeta_que_cabe_se_centra_y_la_que_no_cabe_va_por_arriba() {
        // Teléfono de 844 px: quedan 844 - 90 - 88 = 666 px libres entre las barras.
        assert_eq!(alineacion_de_tarjeta(500.0, 844.0), Alineacion::Centro);
        assert_eq!(alineacion_de_tarjeta(666.0, 844.0), Alineacion::Centro);
        assert_eq!(alineacion_de_tarjeta(667.0, 844.0), Alineacion::Arriba);
        // Pantalla muy baja: nada cabe.
        assert_eq!(alineacion_de_tarjeta(300.0, 200.0), Alineacion::Arriba);
        // Sin dato de la ventana (infinito) siempre se centra.
        assert_eq!(
            alineacion_de_tarjeta(5000.0, f64::INFINITY),
            Alineacion::Centro
        );
    }

    #[test]
    fn el_boton_apagado_dice_por_que() {
        assert_eq!(ayuda_para_continuar(true, false), None);
        assert_eq!(ayuda_para_continuar(true, true), None);
        let seguir = ayuda_para_continuar(false, false).expect("hay ayuda");
        let cierre = ayuda_para_continuar(false, true).expect("hay ayuda");
        assert!(seguir.contains("Elige al menos una opción") && seguir.ends_with("continuar."));
        assert!(cierre.contains("Elige al menos una opción") && cierre.ends_with("terminar."));
        assert!(!seguir.contains('\u{2014}') && !cierre.contains('\u{2014}'));
    }
}

#[cfg(test)]
mod pruebas_a19 {
    use super::*;

    fn r(n: u8, t: &str) -> RespuestaEntrevista {
        RespuestaEntrevista {
            pregunta: n,
            texto: t.to_string(),
        }
    }

    #[test]
    fn sin_respuestas_guardadas_arranca_limpio_en_la_primera() {
        assert!(debe_empezar_limpio(&[]));
        assert_eq!(arranque(&[]), Arranque::Pregunta(0));
        assert_eq!(paso_de(arranque(&[])), 0);
    }

    #[test]
    fn con_respuestas_guardadas_no_se_borra_nada_y_sigue_en_la_primera_sin_responder() {
        let guardadas = [r(1, "Perseguir respuestas"), r(2, "Martín")];
        assert!(!debe_empezar_limpio(&guardadas));
        assert_eq!(arranque(&guardadas), Arranque::Pregunta(2));
        assert_eq!(paso_de(arranque(&guardadas)), 2);
    }

    #[test]
    fn una_pregunta_saltada_cuenta_como_respondida() {
        let guardadas = [r(1, "x"), r(2, ""), r(3, "")];
        assert_eq!(arranque(&guardadas), Arranque::Pregunta(3));
    }

    #[test]
    fn con_un_hueco_retoma_en_el_hueco_y_despues_salta_lo_ya_respondido() {
        let guardadas = [r(1, "a"), r(3, "c"), r(4, "d")];
        assert_eq!(arranque(&guardadas), Arranque::Pregunta(1));
        assert_eq!(
            siguiente_sin_responder(&guardadas, 2),
            Arranque::Pregunta(4),
            "tras responder la 2 no se vuelve a preguntar la 3 ni la 4"
        );
    }

    #[test]
    fn con_las_cinco_el_estado_es_terminado() {
        let cinco: Vec<RespuestaEntrevista> = (1..=5).map(|n| r(n, "")).collect();
        assert_eq!(arranque(&cinco), Arranque::Terminado);
        assert_eq!(paso_de(Arranque::Terminado), TOTAL_PREGUNTAS);
        assert!(!debe_empezar_limpio(&cinco));
        let sin_la_ultima: Vec<RespuestaEntrevista> = (1..=4).map(|n| r(n, "a")).collect();
        assert_eq!(arranque(&sin_la_ultima), Arranque::Pregunta(4));
    }

    #[test]
    fn el_numero_fuera_de_rango_no_cuenta() {
        let guardadas = [r(0, "x"), r(9, "y")];
        assert_eq!(arranque(&guardadas), Arranque::Pregunta(0));
    }

    #[test]
    fn registrar_guarda_tambien_la_saltada_sin_duplicar_ni_mutar() {
        let antes = vec![r(2, "Ana")];
        let con_saltada = registrar_respuesta(&antes, 1, "  ");
        assert_eq!(antes, vec![r(2, "Ana")], "la entrada no cambia");
        assert_eq!(con_saltada, vec![r(1, ""), r(2, "Ana")]);
        let reemplazada = registrar_respuesta(&con_saltada, 1, " Vender ");
        assert_eq!(reemplazada, vec![r(1, "Vender"), r(2, "Ana")]);
    }

    #[test]
    fn el_historial_guardado_sigue_el_orden_y_dice_lo_saltado() {
        let g = opciones_gente(&corpus_de_prueba_a19());
        let guardadas = [r(1, "Perseguir respuestas"), r(2, "")];
        let h = historial_guardado(&guardadas, &g, &[]);
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].0, pregunta(0, &g).etiqueta);
        assert_eq!(h[0].1, "Perseguir respuestas");
        assert_eq!(h[1].1, "La saltaste");
        assert!(historial_guardado(&[], &g, &[]).is_empty());
    }

    fn corpus_de_prueba_a19() -> Corpus {
        memoria::corpus::andina()
    }
}

#[cfg(test)]
mod pruebas_a22 {
    const FUENTE: &str = include_str!("entrevista.rs");

    fn cuerpo_de_tarjeta_pregunta() -> &'static str {
        let desde = FUENTE
            .split("fn tarjeta_pregunta(")
            .nth(1)
            .expect("existe tarjeta_pregunta");
        desde
            .split("fn tarjeta_final(")
            .next()
            .expect("termina antes de tarjeta_final")
    }

    #[test]
    fn las_acciones_van_en_un_contenedor_fijo_despues_del_campo() {
        let c = cuerpo_de_tarjeta_pregunta();
        let fijo = c.find("acciones-fijas").expect("falta acciones-fijas");
        let campo = c.find("<input").expect("falta el campo");
        assert!(campo < fijo, "el campo se lee antes que las acciones");
    }

    #[test]
    fn continuar_se_lee_antes_que_saltar_dentro_del_contenedor_fijo() {
        let c = cuerpo_de_tarjeta_pregunta();
        let fijo = c.find("acciones-fijas").expect("falta acciones-fijas");
        let continuar = c.find("type=\"submit\"").expect("falta Continuar");
        let saltar = c.find("texto=\"Saltar esta\"").expect("falta Saltar");
        assert!(fijo < continuar && continuar < saltar);
    }

    #[test]
    fn la_ayuda_de_continuar_queda_junto_a_los_botones() {
        let c = cuerpo_de_tarjeta_pregunta();
        let fijo = c.find("acciones-fijas").expect("falta acciones-fijas");
        let ayuda = c.find("id=\"ayuda-continuar\"").expect("falta la ayuda");
        assert!(fijo < ayuda);
    }
}

#[cfg(test)]
mod pruebas_a41 {
    #[test]
    fn el_boton_de_cada_fuente_lleva_su_nombre_accesible_con_el_estado() {
        // filas_fuentes vive después de otros módulos de pruebas, así que se corta el archivo en la
        // función (la primera aparición es la real) y no en el primer #[cfg(test)].
        let fuente = include_str!("entrevista.rs");
        let filas = fuente
            .split("fn filas_fuentes")
            .nth(1)
            .and_then(|s| s.split("\n}\n").next())
            .unwrap_or_default();
        assert!(!filas.is_empty(), "existe filas_fuentes");
        assert!(
            filas.contains("aria-label=move || nombre_opcion_fuente"),
            "el botón La uso / No la uso debe nombrar la fuente y el estado"
        );
    }
}

#[cfg(test)]
mod pruebas_a42 {
    use super::subtitulo_zoom;

    fn filas() -> &'static str {
        include_str!("entrevista.rs")
            .split("fn filas_fuentes")
            .nth(1)
            .and_then(|s| s.split("\n}\n").next())
            .unwrap_or_default()
    }

    #[test]
    fn el_subtitulo_de_zoom_sigue_al_estado() {
        assert_eq!(
            subtitulo_zoom(false),
            "Aún sin conectar. Celia escucharía tus reuniones y dejaría el acta."
        );
        assert_eq!(
            subtitulo_zoom(true),
            "Conectada. Celia escuchará tus reuniones y dejará el acta."
        );
        assert!(!subtitulo_zoom(true).contains("sin conectar"));
    }

    #[test]
    fn zoom_usa_el_subtitulo_segun_estado_y_quitar_dice_que_quita() {
        let f = filas();
        assert!(
            f.contains("subtitulo_zoom("),
            "la fila de Zoom usa el subtítulo por estado"
        );
        assert!(
            f.contains("aria-label=\"Quitar Zoom\""),
            "Quitar nombra a Zoom"
        );
    }

    #[test]
    fn el_foco_de_zoom_usa_try_get_untracked_sin_panico() {
        let f = filas();
        assert!(
            f.contains("try_get_untracked().flatten()"),
            "foco seguro si el nodo ya no existe"
        );
        assert!(
            f.contains("set_timeout("),
            "el foco espera a que se pinte la vista nueva"
        );
    }

    #[test]
    fn los_botones_de_fuente_llevan_data_activa_sin_marca_en_el_html() {
        let f = filas();
        assert!(
            f.contains("data-activa=move || activa().to_string()"),
            "falta data-activa"
        );
        assert!(
            !f.contains("class=\"marca\""),
            "el check lo pinta el CSS con ::before"
        );
    }
}
