//! Pantalla Mapa vivo (/mapa) y el componente MapaVivo.
//!
//! El mapa tiene dos columnas: a la izquierda las fuentes (con su total y lo que toca a ventas) y a la
//! derecha las personas y los clientes que aparecen en ellas. Entre las dos corren hebras. Al tocar un
//! nodo se resaltan sus hebras y una frase dice con qué se cruza. Las posiciones salen del mapa completo,
//! así que no se mueven cuando una fuente nueva se conecta: solo aparece lo que faltaba.
//! Todo color sale de las variables del tema; este archivo no escribe ninguno.

use std::collections::{HashMap, HashSet};

use crate::components::{
    AppShell, Boton, ChipFuente, Cifra, DeDondeSalio, Encabezado, Estado, Tarjeta, Variante,
};
use crate::estado::{EstadoApp, RespuestaEntrevista};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_navigate;
use memoria::model::{Cita, Fuente, Mapa as MapaDatos, Nodo, NodoMapa, Tono};
use memoria::motor;

// ---------------------------------------------------------------------------
// Constantes
// ---------------------------------------------------------------------------

const FUENTES_ORDEN: [Fuente; 7] = [
    Fuente::Gmail,
    Fuente::WhatsApp,
    Fuente::Drive,
    Fuente::Calendar,
    Fuente::Slack,
    Fuente::Reunion,
    Fuente::Zoom,
];
/// Lo que Laura ya conectó. Zoom es la única fuente pendiente.
const CONECTADAS_POR_LAURA: [Fuente; 6] = [
    Fuente::Gmail,
    Fuente::WhatsApp,
    Fuente::Drive,
    Fuente::Calendar,
    Fuente::Slack,
    Fuente::Reunion,
];
/// Qué abarca cada conexión (Conexiones de Andina). Es el "de dónde salió" de las cifras.
const ALCANCE: [(Fuente, &str); 6] = [
    (Fuente::Gmail, "Gmail: ventas@andina.co y laura@andina.co"),
    (Fuente::WhatsApp, "WhatsApp: grupos de clientes y de bodega"),
    (
        Fuente::Drive,
        "Google Drive: Ventas, Finanzas, Legal y Personas",
    ),
    (
        Fuente::Calendar,
        "Google Calendar: el de Laura y el del comité",
    ),
    (Fuente::Slack, "Slack: canales de ventas, bodega y general"),
    (Fuente::Reunion, "Reuniones transcritas por Celia"),
];
const CIFRAS: [(Fuente, &str); 4] = [
    (Fuente::Gmail, "Correos"),
    (Fuente::Drive, "Archivos"),
    (Fuente::Reunion, "Reuniones"),
    (Fuente::Slack, "Canales de Slack"),
];
/// La invitación a seguir, junto al botón que lleva a Permisos.
const SIGUIENTE_PASO: &str = "Siguiente paso: decidir qué comparte cada área.";
const SUGERENCIA: &str = "Toca una fuente o un nombre para ver con qué se cruza.";
const VACIO: &str =
    "Laura ya conectó estas fuentes. Celia empieza a leerlas con tu primera respuesta.";
/// Sin ninguna fuente encendida porque Sofía las apagó todas.
const VACIO_APAGADAS: &str = "Apagaste todas las fuentes, por eso el mapa está vacío.";

/// Geometría. Las x son porcentajes del ancho del mapa; las y, píxeles.
const MARGEN: f64 = 3.0;
const ANCHO_CAJA: f64 = 35.0;
const X_FUENTE: f64 = MARGEN + ANCHO_CAJA;
const X_NOMBRE: f64 = 100.0 - MARGEN - ANCHO_CAJA;
const CABECERA: f64 = 34.0;
const SUBTITULO: f64 = 30.0;
const SEPARACION: f64 = 6.0;
const PIE: f64 = 14.0;
const AIRE_FUENTE: f64 = 10.0;
const GROSOR_MIN: f64 = 1.0;
const GROSOR_MAX: f64 = 3.0;
/// Trazo de una hebra que se dibuja al entrar (largo de sobra: el CSS base asume 600 y no alcanza con trazo fijo).
const TRAZO_ANIMADO: &str = "stroke-dasharray: 1200; stroke-dashoffset: 1200;";
const TRAZO_FIJO: &str = "stroke-dasharray: none; stroke-dashoffset: 0;";

/// Animación: escalón entre nodos, tope para que nunca tarde, y retraso corto cuando solo llega uno.
const RETRASO_BASE: u32 = 120;
const PASO_RETRASO: u32 = 55;
const RETRASO_TOPE: u32 = 1100;
const PASO_SUELTO: u32 = 40;
const RETRASO_SUELTO: u32 = 160;

#[derive(Clone, Copy)]
struct Medidas {
    /// Alto de la caja de un nombre.
    fila: f64,
    /// Alto de la caja de una fuente.
    fuente: f64,
}
const NORMAL: Medidas = Medidas {
    fila: 44.0,
    fuente: 66.0,
};
const COMPACTA: Medidas = Medidas {
    fila: 44.0,
    fuente: 50.0,
};

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas)
// ---------------------------------------------------------------------------

/// "12.480": punto como separador de miles.
fn miles(n: u32) -> String {
    let digitos = n.to_string();
    let mut texto = String::new();
    for (i, d) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            texto.push('.');
        }
        texto.push(d);
    }
    texto
}

/// "12.480 correos", "1 canal". Sin conteo (cero) no hay texto.
fn conteo_texto(fuente: Fuente, n: u32) -> Option<String> {
    let (uno, varios) = match fuente {
        Fuente::Gmail => ("correo", "correos"),
        Fuente::Drive => ("archivo", "archivos"),
        Fuente::Reunion => ("reunión", "reuniones"),
        Fuente::Slack => ("canal", "canales"),
        Fuente::WhatsApp => ("grupo", "grupos"),
        Fuente::Calendar => ("calendario", "calendarios"),
        Fuente::Zoom => return None,
    };
    (n > 0).then(|| format!("{} {}", miles(n), if n == 1 { uno } else { varios }))
}

fn nombre_corto(fuente: Fuente) -> &'static str {
    match fuente {
        Fuente::Gmail => "Gmail",
        Fuente::WhatsApp => "WhatsApp",
        Fuente::Drive => "Drive",
        Fuente::Calendar => "Calendar",
        Fuente::Slack => "Slack",
        Fuente::Reunion => "Reuniones",
        Fuente::Zoom => "Zoom",
    }
}

/// "a", "a y b", "a, b y c".
fn unir_y(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [uno] => uno.clone(),
        [primeros @ .., ultimo] => format!("{} y {ultimo}", primeros.join(", ")),
    }
}

/// Lo primero de una lista y cuántos más: "a, b, c y 2 más".
fn lista_corta(items: &[String], max: usize) -> String {
    if items.len() <= max {
        return unir_y(items);
    }
    format!("{} y {} más", items[..max].join(", "), items.len() - max)
}

/// Lista nueva con la fuente añadida, sin repetirla.
fn con_fuente(actuales: &[Fuente], nueva: Fuente) -> Vec<Fuente> {
    let mut lista = actuales.to_vec();
    if !lista.contains(&nueva) {
        lista.push(nueva);
    }
    lista
}

/// Fuentes del mapa de /mapa: las seis de Laura más las que Sofía conectó (Zoom).
fn fuentes_de_andina(extra: &[Fuente]) -> Vec<Fuente> {
    FUENTES_ORDEN
        .iter()
        .copied()
        .filter(|f| CONECTADAS_POR_LAURA.contains(f) || extra.contains(f))
        .collect()
}

fn indice_fuente(fuente: Fuente) -> usize {
    FUENTES_ORDEN
        .iter()
        .position(|f| *f == fuente)
        .unwrap_or_default()
}

/// Dónde cae cada caja. Se calcula una vez sobre el mapa completo.
#[derive(Clone, Debug, PartialEq)]
struct Disposicion {
    alto: f64,
    /// Centro (y) de cada persona y cliente, por id de nodo.
    derecha: HashMap<String, f64>,
    /// Título de cada grupo de la derecha y su centro (y).
    titulos: Vec<(&'static str, f64)>,
    /// Centro (y) de las siete fuentes, en el orden de FUENTES_ORDEN.
    fuentes: Vec<f64>,
}

fn disponer(m: &MapaDatos, medidas: Medidas) -> Disposicion {
    let paso = medidas.fila + 6.0;
    let personas: Vec<&NodoMapa> = m
        .nodos
        .iter()
        .filter(|n| matches!(n.nodo, Nodo::Persona(_)))
        .collect();
    let clientes: Vec<&NodoMapa> = m
        .nodos
        .iter()
        .filter(|n| matches!(n.nodo, Nodo::Cliente(_)))
        .collect();
    let grupos = [("Personas", personas), ("Clientes", clientes)];

    let mut derecha = HashMap::new();
    let mut titulos = Vec::new();
    let mut cursor = CABECERA;
    for (i, (titulo, nodos)) in grupos.iter().filter(|(_, n)| !n.is_empty()).enumerate() {
        if i == 0 {
            titulos.push((*titulo, CABECERA / 2.0));
        } else {
            cursor += SEPARACION;
            titulos.push((*titulo, cursor + SUBTITULO / 2.0));
            cursor += SUBTITULO;
        }
        for n in nodos {
            derecha.insert(n.id.clone(), cursor + paso / 2.0);
            cursor += paso;
        }
    }
    let cuerpo = (cursor - CABECERA).max(7.0 * (medidas.fuente + AIRE_FUENTE));
    let franja = cuerpo / 7.0;
    Disposicion {
        alto: CABECERA + cuerpo + PIE,
        derecha,
        titulos,
        fuentes: (0..7)
            .map(|j| CABECERA + (j as f64 + 0.5) * franja)
            .collect(),
    }
}

/// Curva suave de la fuente al nombre (el mapa dibuja en un lienzo de 100 de ancho).
fn camino(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    let medio = (x1 + x2) / 2.0;
    format!("M {x1:.1} {y1:.1} C {medio:.1} {y1:.1}, {medio:.1} {y2:.1}, {x2:.1} {y2:.1}")
}

/// Una hebra: la línea entre una fuente y un nombre.
#[derive(Clone, Debug, PartialEq)]
struct Hebra {
    clave: String,
    de: String,
    a: String,
    camino: String,
    grosor: f64,
}

fn grosor(peso: u32, maximo: u32) -> f64 {
    let parte = f64::from(peso) / f64::from(maximo.max(1));
    GROSOR_MIN + (GROSOR_MAX - GROSOR_MIN) * parte.clamp(0.0, 1.0).sqrt()
}

/// Las hebras que se ven: solo las que unen una fuente con una persona o un cliente.
fn hebras(m: &MapaDatos, d: &Disposicion) -> Vec<Hebra> {
    let fuente_de_id: HashMap<&str, Fuente> = m
        .nodos
        .iter()
        .filter_map(|n| match n.nodo {
            Nodo::Fuente(f) => Some((n.id.as_str(), f)),
            _ => None,
        })
        .collect();
    let maximo = m.hilos.iter().map(|h| h.peso).max().unwrap_or(1);
    m.hilos
        .iter()
        .filter_map(|h| {
            let fuente = fuente_de_id.get(h.de.as_str())?;
            let y_fuente = *d.fuentes.get(indice_fuente(*fuente))?;
            let y_nombre = *d.derecha.get(&h.a)?;
            Some(Hebra {
                clave: format!("{}>{}", h.de, h.a),
                de: h.de.clone(),
                a: h.a.clone(),
                camino: camino(X_FUENTE, y_fuente, X_NOMBRE, y_nombre),
                grosor: grosor(h.peso, maximo),
            })
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Tipo {
    Fuente,
    Nombre,
    Tema,
}

fn tipos(m: &MapaDatos) -> HashMap<&str, Tipo> {
    m.nodos
        .iter()
        .map(|n| {
            let tipo = match n.nodo {
                Nodo::Fuente(_) => Tipo::Fuente,
                Nodo::Persona(_) | Nodo::Cliente(_) => Tipo::Nombre,
                Nodo::Tema(_) => Tipo::Tema,
            };
            (n.id.as_str(), tipo)
        })
        .collect()
}

/// Con qué está unido un nodo: de una fuente salen nombres, de un nombre salen fuentes.
fn vecinos(m: &MapaDatos, id: &str) -> HashSet<String> {
    let tipo = tipos(m);
    m.hilos
        .iter()
        .filter_map(|h| {
            let par = (tipo.get(h.de.as_str())?, tipo.get(h.a.as_str())?);
            if !matches!(
                par,
                (Tipo::Fuente, Tipo::Nombre) | (Tipo::Nombre, Tipo::Fuente)
            ) {
                return None;
            }
            if h.de == id {
                Some(h.a.clone())
            } else if h.a == id {
                Some(h.de.clone())
            } else {
                None
            }
        })
        .collect()
}

/// La frase que explica un nodo elegido. Vacía si el id no existe.
fn frase_seleccion(m: &MapaDatos, id: &str) -> String {
    let Some(nodo) = m.nodos.iter().find(|n| n.id == id) else {
        return String::new();
    };
    let cerca = vecinos(m, id);
    let vecinos_en_orden = m.nodos.iter().filter(|n| cerca.contains(&n.id));
    match nodo.nodo {
        Nodo::Fuente(f) => {
            let nombres: Vec<String> = vecinos_en_orden.map(|n| n.etiqueta.clone()).collect();
            if nombres.is_empty() {
                format!("{} todavía no se cruza con nadie.", nombre_corto(f))
            } else {
                format!(
                    "{} se cruza con {}.",
                    nombre_corto(f),
                    lista_corta(&nombres, 4)
                )
            }
        }
        Nodo::Persona(_) | Nodo::Cliente(_) => {
            let fuentes: Vec<String> = vecinos_en_orden
                .filter_map(|n| match n.nodo {
                    Nodo::Fuente(f) => Some(nombre_corto(f).to_string()),
                    _ => None,
                })
                .collect();
            if fuentes.is_empty() {
                format!("{} todavía no aparece en ninguna fuente.", nodo.etiqueta)
            } else {
                format!("{} vive en {}.", nodo.etiqueta, unir_y(&fuentes))
            }
        }
        Nodo::Tema(_) => String::new(),
    }
}

/// La fuente que corresponde al ícono de una ubicación de "Dónde vive cada cosa".
fn fuente_de_ubicacion(texto: &str) -> Fuente {
    let t = texto.to_lowercase();
    let tiene = |palabras: &[&str]| palabras.iter().any(|p| t.contains(p));
    if tiene(&["drive"]) {
        Fuente::Drive
    } else if tiene(&["slack"]) {
        Fuente::Slack
    } else if tiene(&["calendar"]) {
        Fuente::Calendar
    } else if tiene(&["acta", "reunion", "reunión", "comité"]) {
        Fuente::Reunion
    } else if tiene(&["correo", "gmail"]) {
        Fuente::Gmail
    } else if tiene(&["whatsapp"]) {
        Fuente::WhatsApp
    } else {
        Fuente::Drive
    }
}

/// Retraso de entrada. Al abrir la pantalla los nodos entran en cascada; después, uno suelto casi no espera.
/// Con movimiento reducido no hay espera.
fn retraso_ms(inicial: bool, indice: usize, reducido: bool) -> u32 {
    if reducido {
        return 0;
    }
    let i = u32::try_from(indice).unwrap_or(u32::MAX);
    if inicial {
        RETRASO_BASE
            .saturating_add(i.saturating_mul(PASO_RETRASO))
            .min(RETRASO_TOPE)
    } else {
        i.saturating_mul(PASO_SUELTO).min(RETRASO_SUELTO)
    }
}

/// Cómo se ve un nodo según lo que haya elegido Sofía.
#[derive(Clone, Copy, PartialEq)]
enum Resalte {
    Normal,
    Elegido,
    Cercano,
    Atenuado,
}

impl Resalte {
    fn de(activo: Option<&str>, id: &str, cercanos: &HashSet<String>) -> Self {
        match activo {
            None => Self::Normal,
            Some(a) if a == id => Self::Elegido,
            Some(_) if cercanos.contains(id) => Self::Cercano,
            Some(_) => Self::Atenuado,
        }
    }

    fn estilo(self) -> &'static str {
        match self {
            Self::Normal => "",
            Self::Elegido => "border-color: var(--acento); background: var(--acento-suave);",
            Self::Cercano => "border-color: var(--acento-borde);",
            Self::Atenuado => "opacity: 0.55;",
        }
    }
}

fn id_de_fuente(m: &MapaDatos, fuente: Fuente) -> Option<String> {
    m.nodos
        .iter()
        .find(|n| n.nodo == Nodo::Fuente(fuente))
        .map(|n| n.id.clone())
}

/// Versión de la nota para pantalla angosta: el chip de fuente mide un tercio de la tarjeta y la
/// nota larga no cabe en una línea de 12 letras. Solo "Conectada por Laura" se acorta.
fn nota_corta(nota: &'static str) -> &'static str {
    match nota {
        "Conectada por Laura" => "Por Laura",
        otra => otra,
    }
}

/// Lo que dice una fuente que no está entre las que Sofía usa. Las seis de Laura sí están
/// conectadas; solo las demás (Zoom) están sin conectar. "No la usas" se dice solo cuando Sofía ya
/// respondió la pregunta de fuentes y la dejó apagada: antes sería afirmar algo que no dijo.
fn nota_sin_usar(fuente: Fuente, fuentes_respondidas: bool) -> &'static str {
    match (CONECTADAS_POR_LAURA.contains(&fuente), fuentes_respondidas) {
        (true, true) => "No la usas",
        (true, false) => "Conectada por Laura",
        (false, _) => "Sin conectar",
    }
}

/// Si Sofía dejó apagada esta fuente de Laura: ya contestó la pregunta de fuentes, o apagó el
/// interruptor ahora mismo (sin esperar a Continuar). Se sabe porque las respuestas 1 y 2 encienden
/// sus fuentes; si una de esas falta, la apagó ella.
fn fuente_apagada(
    fuente: Fuente,
    respuestas: &[RespuestaEntrevista],
    conectadas: &[Fuente],
) -> bool {
    if !CONECTADAS_POR_LAURA.contains(&fuente) || conectadas.contains(&fuente) {
        return false;
    }
    if fuentes_respondidas(respuestas) {
        return true;
    }
    respuestas
        .iter()
        .any(|r| super::entrevista::fuentes_al_responder(r.pregunta).contains(&fuente))
}

/// Lo que dice el mapa cuando no hay ninguna fuente encendida: o Laura las conectó y Celia aún no
/// empieza, o Sofía las apagó todas.
fn texto_vacio(respuestas: &[RespuestaEntrevista], conectadas: &[Fuente]) -> &'static str {
    let apagada = CONECTADAS_POR_LAURA
        .iter()
        .any(|f| fuente_apagada(*f, respuestas, conectadas));
    if apagada { VACIO_APAGADAS } else { VACIO }
}

/// Número de la pregunta de la entrevista que pregunta qué fuentes usa Sofía.
const PREGUNTA_DE_FUENTES: u8 = 3;

/// True cuando Sofía ya pasó por la pregunta de fuentes (la respondió o la saltó).
fn fuentes_respondidas(respuestas: &[RespuestaEntrevista]) -> bool {
    respuestas.iter().any(|r| r.pregunta == PREGUNTA_DE_FUENTES)
}

pub(super) fn movimiento_reducido() -> bool {
    web_sys::window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|m| m.matches())
}

// ---------------------------------------------------------------------------
// Vista
// ---------------------------------------------------------------------------

/// Punto del color de su tipo (las clases nodo-* del mapa ponen el relleno desde el tema).
#[component]
fn Punto(clase: &'static str) -> impl IntoView {
    view! {
        <svg viewBox="0 0 8 8" aria-hidden="true" style="width: 8px; height: 8px; flex: none">
            <circle class=clase cx="4" cy="4" r="4"></circle>
        </svg>
    }
}

/// Mapa vivo reutilizable. "fuentes": las conectadas; con todas es el mapa completo.
/// "compacto": versión para la columna de la entrevista.
#[component]
pub fn MapaVivo(
    #[prop(into)] fuentes: Signal<Vec<Fuente>>,
    #[prop(optional)] compacto: bool,
) -> impl IntoView {
    let estado = EstadoApp::usar();
    let medidas = if compacto { COMPACTA } else { NORMAL };
    let completo = estado.corpus.with_value(motor::mapa);
    let disp = StoredValue::new(disponer(&completo, medidas));
    let alto = disp.with_value(|d| d.alto);
    let titulos = disp.with_value(|d| d.titulos.clone());

    let parcial = Memo::new(move |_| {
        let conectadas = fuentes.get();
        estado
            .corpus
            .with_value(|c| motor::mapa_parcial(c, &conectadas))
    });
    let fijo = RwSignal::new(None::<String>);
    let sobre = RwSignal::new(None::<String>);
    let activo = Memo::new(move |_| sobre.get().or_else(|| fijo.get()));
    let cercanos = Memo::new(move |_| {
        activo
            .get()
            .map(|id| parcial.with(|m| vecinos(m, &id)))
            .unwrap_or_default()
    });
    // Lo de Laura se marca "No la usas" cuando Sofía lo apaga (en el acto) o ya respondió la pregunta
    // de fuentes; antes de eso sigue "Conectada por Laura".
    let apagada = move |fuente: Fuente| {
        estado
            .respuestas
            .with(|r| fuentes.with(|f| fuente_apagada(fuente, r, f)))
    };
    let reducido = movimiento_reducido();
    let inicial = StoredValue::new(true);
    Effect::new(move |_| inicial.set_value(false));

    let resalte =
        move |id: &str| activo.with(|a| cercanos.with(|c| Resalte::de(a.as_deref(), id, c)));
    let elegir = move |id: String| {
        fijo.update(|actual| {
            *actual = if actual.as_deref() == Some(id.as_str()) {
                None
            } else {
                Some(id)
            }
        })
    };

    let cajas_fuente = move |(j, fuente, conectada): (usize, Fuente, bool)| {
        let y = disp.with_value(|d| d.fuentes[j]);
        let demora = retraso_ms(inicial.get_value(), j, reducido);
        let posicion = format!(
            "position: absolute; left: {MARGEN}%; width: {ANCHO_CAJA}%; top: {:.1}px; height: {}px; padding: 6px 10px; display: flex; flex-direction: column; align-items: flex-start; justify-content: center; gap: 0; text-align: left; font-size: 14px; line-height: 1.3; animation: subir 520ms var(--ease) both; animation-delay: {demora}ms;",
            y - medidas.fuente / 2.0,
            medidas.fuente
        );
        if !conectada {
            let nota = move || nota_sin_usar(fuente, apagada(fuente));
            return view! {
                <div
                    class="chip-fuente"
                    style=format!("{posicion} border-style: dashed; max-width: none;")
                    role="group"
                    aria-label=move || format!("{}, {}", nombre_corto(fuente), nota())
                >
                    <span class="fila-titulo">{nombre_corto(fuente)}</span>
                    <span class="texto-3">
                        <span class="texto-largo">{nota}</span>
                        <span class="texto-corto" aria-hidden="true">
                            {move || nota_corta(nota())}
                        </span>
                    </span>
                </div>
            }
            .into_any();
        }
        let id = move || parcial.with(|m| id_de_fuente(m, fuente));
        let linea_total = move || {
            parcial.with(|m| {
                m.conteos
                    .iter()
                    .find(|(f, _)| *f == fuente)
                    .and_then(|(f, n)| conteo_texto(*f, *n))
                    .unwrap_or_else(|| "Conectada".to_string())
            })
        };
        let linea_ventas = move || {
            if compacto {
                return None;
            }
            parcial.with(|m| {
                m.nodos
                    .iter()
                    .find(|n| n.nodo == Nodo::Fuente(fuente) && n.peso > 0)
                    .map(|n| format!("{} en ventas", miles(n.peso)))
            })
        };
        view! {
            <button
                type="button"
                class="chip-fuente"
                style=move || {
                    let r = id().map(|i| resalte(&i)).unwrap_or(Resalte::Normal);
                    format!("{posicion} max-width: none; cursor: pointer; transition: opacity 200ms var(--ease), border-color 200ms var(--ease), background 200ms var(--ease); {}", r.estilo())
                }
                aria-pressed=move || {
                    if id().is_some() && fijo.with(|f| f.as_deref() == id().as_deref()) { "true" } else { "false" }
                }
                on:click=move |_| { if let Some(i) = id() { elegir(i) } }
                on:mouseenter=move |_| sobre.set(id())
                on:mouseleave=move |_| sobre.set(None)
                on:focus=move |_| sobre.set(id())
                on:blur=move |_| sobre.set(None)
            >
                <span class="fila-fuente-nombre" style="display: flex; align-items: center; gap: 8px">
                    <Punto clase="nodo-fuente" />
                    <span class="fila-titulo">{nombre_corto(fuente)}</span>
                </span>
                <span class="texto-3" style="color: var(--tinta-2)">{linea_total}</span>
                {move || linea_ventas().map(|t| view! { <span class="texto-3">{t}</span> })}
            </button>
        }
        .into_any()
    };

    let cajas_nombre = move |(orden, nodo, y): (usize, NodoMapa, f64)| {
        let demora = retraso_ms(inicial.get_value(), orden + 7, reducido);
        let clase_punto = if matches!(nodo.nodo, Nodo::Persona(_)) {
            "nodo-persona"
        } else {
            "nodo-cliente"
        };
        let posicion = format!(
            "position: absolute; left: {X_NOMBRE}%; width: {ANCHO_CAJA}%; top: {:.1}px; height: {}px; padding: 0 10px; text-align: left; font-size: 13px; line-height: 1.2; cursor: pointer; max-width: none; animation: subir 520ms var(--ease) both; animation-delay: {demora}ms; transition: opacity 200ms var(--ease), border-color 200ms var(--ease), background 200ms var(--ease);",
            y - medidas.fila / 2.0,
            medidas.fila
        );
        let id = nodo.id.clone();
        let id_estilo = id.clone();
        let id_pulsado = id.clone();
        let id_clic = id.clone();
        let id_entra = id.clone();
        let id_foco = id.clone();
        view! {
            <button
                type="button"
                class="chip-fuente"
                style=move || format!("{posicion} {}", resalte(&id_estilo).estilo())
                aria-pressed=move || {
                    if fijo.with(|f| f.as_deref() == Some(id_pulsado.as_str())) { "true" } else { "false" }
                }
                on:click=move |_| elegir(id_clic.clone())
                on:mouseenter=move |_| sobre.set(Some(id_entra.clone()))
                on:mouseleave=move |_| sobre.set(None)
                on:focus=move |_| sobre.set(Some(id_foco.clone()))
                on:blur=move |_| sobre.set(None)
            >
                <Punto clase=clase_punto />
                <span>{nodo.etiqueta}</span>
            </button>
        }
    };

    let trazo = if reducido { TRAZO_FIJO } else { TRAZO_ANIMADO };
    let pintar_hebra = move |(orden, h): (usize, Hebra)| {
        let demora = retraso_ms(inicial.get_value(), orden / 2 + 3, reducido);
        let (de, a, g) = (h.de.clone(), h.a.clone(), h.grosor);
        view! {
            <path
                class="hilo hilo-nuevo"
                d=h.camino
                vector-effect="non-scaling-stroke"
                style=move || {
                    let base = format!("{trazo} animation-delay: {demora}ms; transition: opacity 200ms var(--ease), stroke 200ms var(--ease);");
                    match activo.get() {
                        None => format!("{base} stroke-width: {g:.1}px;"),
                        Some(id) if id == de || id == a => format!("{base} stroke: var(--acento); stroke-width: {:.1}px;", g + 1.0),
                        Some(_) => format!("{base} stroke-width: {g:.1}px; opacity: 0.12;"),
                    }
                }
            ></path>
        }
    };

    let resumen = move || {
        let conectadas = fuentes.with(|f| f.iter().filter(|x| **x != Fuente::Zoom).count());
        let nombres = parcial.with(|m| {
            m.nodos
                .iter()
                .filter(|n| !matches!(n.nodo, Nodo::Fuente(_) | Nodo::Tema(_)))
                .count()
        });
        format!(
            "Mapa de dónde vive la información de Andina: {conectadas} fuentes conectadas y {nombres} personas y clientes."
        )
    };
    let frase = move || {
        activo
            .get()
            .map(|id| parcial.with(|m| frase_seleccion(m, &id)))
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| {
                if compacto {
                    String::new()
                } else {
                    SUGERENCIA.to_string()
                }
            })
    };

    view! {
        <div class="pila">
            <div class="mapa" role="group" aria-label=resumen style=format!("position: relative; aspect-ratio: auto; height: {alto:.0}px;")>
                <svg viewBox=format!("0 0 100 {alto:.0}") preserveAspectRatio="none" aria-hidden="true" style="position: absolute; inset: 0; pointer-events: none">
                    <For
                        each=move || {
                            let d = disp.get_value();
                            parcial.with(|m| hebras(m, &d)).into_iter().enumerate().collect::<Vec<_>>()
                        }
                        key=|(_, h)| h.clave.clone()
                        children=pintar_hebra
                    />
                </svg>
                <span class="etiqueta" style=format!("position: absolute; left: {MARGEN}%; top: {:.0}px", CABECERA / 2.0 - 8.0)>"Fuentes"</span>
                {titulos
                    .into_iter()
                    .map(|(texto, y)| view! {
                        <span class="etiqueta" style=format!("position: absolute; left: {X_NOMBRE}%; top: {:.0}px", y - 8.0)>{texto}</span>
                    })
                    .collect_view()}
                <For
                    each=move || {
                        let conectadas = fuentes.get();
                        FUENTES_ORDEN
                            .iter()
                            .enumerate()
                            .map(|(j, f)| (j, *f, conectadas.contains(f)))
                            .collect::<Vec<_>>()
                    }
                    key=|(_, f, conectada)| (*f, *conectada)
                    children=cajas_fuente
                />
                <For
                    each=move || {
                        let d = disp.get_value();
                        parcial.with(|m| {
                            m.nodos
                                .iter()
                                .filter_map(|n| d.derecha.get(&n.id).map(|y| (n.clone(), *y)))
                                .enumerate()
                                .map(|(i, (n, y))| (i, n, y))
                                .collect::<Vec<_>>()
                        })
                    }
                    key=|(_, n, _)| n.id.clone()
                    children=cajas_nombre
                />
                <Show when=move || fuentes.with(|f| f.is_empty())>
                    <p class="texto-2" style="position: absolute; left: 62%; right: 3%; top: 50%; transform: translateY(-50%); text-align: left">
                        {move || estado.respuestas.with(|r| fuentes.with(|f| texto_vacio(r, f)))}
                    </p>
                </Show>
            </div>
            <p class="texto-2" role="status" aria-live="polite">{frase}</p>
        </div>
    }
}

/// Citas de las conexiones: de dónde salen las cifras de arriba.
fn citas_de_conexiones(m: &MapaDatos) -> Vec<Cita> {
    ALCANCE
        .iter()
        .filter_map(|(f, ubicacion)| {
            let (_, total) = m.conteos.iter().find(|(x, _)| x == f)?;
            Some(Cita {
                registro_id: String::new(),
                fuente: *f,
                ubicacion: (*ubicacion).to_string(),
                detalle: conteo_texto(*f, *total).unwrap_or_default(),
            })
        })
        .collect()
}

#[component]
pub fn Mapa() -> impl IntoView {
    let estado = EstadoApp::usar();
    let navegar = use_navigate();
    let ir_a_permisos = Callback::new(move |()| navegar("/permisos", Default::default()));
    let conectar_zoom = Callback::new(move |()| {
        estado
            .fuentes_conectadas
            .update(|v| *v = con_fuente(v, Fuente::Zoom));
    });
    let fuentes = Signal::derive(move || fuentes_de_andina(&estado.fuentes_conectadas.get()));
    let zoom_conectado = Memo::new(move |_| {
        estado
            .fuentes_conectadas
            .with(|f| f.contains(&Fuente::Zoom))
    });
    let datos = estado.corpus.with_value(motor::mapa);

    let cifras = CIFRAS
        .iter()
        .filter_map(|(f, etiqueta)| {
            let (_, total) = datos.conteos.iter().find(|(x, _)| x == f)?;
            let nota = datos
                .nodos
                .iter()
                .find(|n| n.nodo == Nodo::Fuente(*f) && n.peso > 0)
                .map(|n| format!("{} en ventas", miles(n.peso)));
            Some((miles(*total), (*etiqueta).to_string(), nota))
        })
        .collect::<Vec<_>>();
    let citas = citas_de_conexiones(&datos);
    let donde_vive = datos
        .donde_vive
        .iter()
        .map(|(tema, donde)| {
            let cita = Cita {
                registro_id: String::new(),
                fuente: fuente_de_ubicacion(donde),
                ubicacion: donde.clone(),
                detalle: String::new(),
            };
            view! {
                <div class="fila">
                    <div class="fila-cuerpo">
                        <span class="fila-titulo">{tema.clone()}</span>
                        <div class="fuentes"><ChipFuente cita=cita /></div>
                    </div>
                </div>
            }
        })
        .collect_view();

    view! {
        <AppShell>
            <Title text="Mapa vivo · Mycelium" />
            <Encabezado
                etiqueta="Mapa vivo".to_string()
                titulo="Dónde vive lo que sabe Andina".to_string()
                bajada="Celia leyó las fuentes que Laura conectó. Toca una fuente o un nombre y verás con qué se cruza.".to_string()
            />
            <div class="fila-h">
                <p class="texto-2">{SIGUIENTE_PASO}</p>
                <Boton texto="Definir permisos".to_string() variante=Variante::Primario al_hacer_clic=ir_a_permisos />
            </div>
            <div class="dos-columnas">
                <div class="pila">
                    <MapaVivo fuentes=fuentes />
                </div>
                <div class="pila">
                    <Tarjeta titulo="Dónde vive cada cosa".to_string()>
                        <div>{donde_vive}</div>
                    </Tarjeta>
                    <Tarjeta titulo="Zoom".to_string()>
                        <Show
                            when=move || zoom_conectado.get()
                            fallback=move || view! {
                                <p class="texto-2">"Es la única fuente sin conectar. Con Zoom, Celia escucha tus reuniones y deja el acta."</p>
                                <Estado texto="Sin conectar".to_string() tono=Tono::Atencion />
                                <div class="fila-h">
                                    <Boton texto="Conectar Zoom".to_string() variante=Variante::Secundario al_hacer_clic=conectar_zoom />
                                </div>
                            }
                        >
                            <p class="texto-2">"Celia escuchará tu próxima reunión y dejará el acta."</p>
                            <Estado texto="Conectada".to_string() tono=Tono::Bien />
                        </Show>
                    </Tarjeta>
                </div>
            </div>
            <div class="rejilla" style="grid-template-columns: repeat(auto-fit, minmax(200px, 1fr))">
                {cifras
                    .into_iter()
                    .map(|(valor, etiqueta, nota)| match nota {
                        Some(n) => view! { <Cifra valor=valor etiqueta=etiqueta nota=n /> }.into_any(),
                        None => view! { <Cifra valor=valor etiqueta=etiqueta /> }.into_any(),
                    })
                    .collect_view()}
            </div>
            <Tarjeta>
                <DeDondeSalio citas=citas />
            </Tarjeta>
        </AppShell>
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use memoria::corpus::andina;

    fn completo() -> MapaDatos {
        motor::mapa(&andina())
    }

    fn respuesta(pregunta: u8) -> RespuestaEntrevista {
        RespuestaEntrevista {
            pregunta,
            texto: String::new(),
        }
    }

    #[test]
    fn una_fuente_de_laura_que_sofia_apago_dice_no_la_usas() {
        for f in CONECTADAS_POR_LAURA {
            let nota = nota_sin_usar(f, true);
            assert_eq!(nota, "No la usas", "{f:?}");
            assert!(!nota.contains("Sin conectar"));
        }
    }

    #[test]
    fn antes_de_la_pregunta_de_fuentes_no_se_afirma_que_no_las_usa() {
        for f in CONECTADAS_POR_LAURA {
            let nota = nota_sin_usar(f, false);
            assert_eq!(nota, "Conectada por Laura", "{f:?}");
            assert!(!nota.contains("No la usas"));
        }
    }

    #[test]
    fn toda_nota_de_fuente_tiene_version_corta_de_doce_letras_o_menos() {
        for f in [Fuente::Zoom, Fuente::Gmail, Fuente::Slack] {
            for respondida in [false, true] {
                let larga = nota_sin_usar(f, respondida);
                let corta = nota_corta(larga);
                assert!(corta.chars().count() <= 12, "{corta:?}");
                assert!(!corta.is_empty());
                assert!(!corta.contains('\u{2014}'));
                assert!(
                    corta == larga || larga.ends_with("Laura"),
                    "{larga:?} {corta:?}"
                );
            }
        }
        assert_eq!(nota_corta("Conectada por Laura"), "Por Laura");
        assert_eq!(nota_corta("No la usas"), "No la usas");
        assert_eq!(nota_corta("Sin conectar"), "Sin conectar");
    }

    #[test]
    fn zoom_sigue_sin_conectar_antes_y_despues() {
        assert_eq!(nota_sin_usar(Fuente::Zoom, false), "Sin conectar");
        assert_eq!(nota_sin_usar(Fuente::Zoom, true), "Sin conectar");
        for f in [Fuente::Zoom, Fuente::Gmail] {
            for respondida in [false, true] {
                assert!(!nota_sin_usar(f, respondida).contains('\u{2014}'));
            }
        }
    }

    const TODAS_LAS_DE_LAURA: [Fuente; 6] = CONECTADAS_POR_LAURA;

    fn sin(fuente: Fuente) -> Vec<Fuente> {
        TODAS_LAS_DE_LAURA
            .iter()
            .copied()
            .filter(|f| *f != fuente)
            .collect()
    }

    #[test]
    fn antes_de_responder_nada_las_fuentes_de_laura_no_estan_apagadas() {
        for f in CONECTADAS_POR_LAURA {
            assert!(!fuente_apagada(f, &[], &[]), "{f:?}");
            assert!(!fuente_apagada(
                f,
                &[respuesta(1)],
                &[Fuente::Gmail, Fuente::Drive]
            ));
        }
    }

    #[test]
    fn la_fuente_que_sofia_apaga_en_la_pregunta_3_se_marca_en_el_acto() {
        // Preguntas 1 y 2 respondidas, la 3 abierta: Sofía apaga WhatsApp sin pulsar Continuar.
        let respuestas = [respuesta(1), respuesta(2)];
        assert!(fuente_apagada(
            Fuente::WhatsApp,
            &respuestas,
            &sin(Fuente::WhatsApp)
        ));
        assert_eq!(
            nota_sin_usar(
                Fuente::WhatsApp,
                fuente_apagada(Fuente::WhatsApp, &respuestas, &sin(Fuente::WhatsApp))
            ),
            "No la usas"
        );
        // Las que siguen encendidas no se marcan.
        assert!(!fuente_apagada(
            Fuente::Gmail,
            &respuestas,
            &sin(Fuente::WhatsApp)
        ));
    }

    #[test]
    fn apagar_una_fuente_de_la_pregunta_1_tambien_cuenta_si_la_2_aun_no_se_responde() {
        assert!(fuente_apagada(
            Fuente::Gmail,
            &[respuesta(1)],
            &[Fuente::Drive]
        ));
        // WhatsApp la enciende la pregunta 2, que todavía no pasó.
        assert!(!fuente_apagada(
            Fuente::WhatsApp,
            &[respuesta(1)],
            &[Fuente::Drive]
        ));
    }

    #[test]
    fn con_la_pregunta_3_respondida_toda_fuente_de_laura_fuera_esta_apagada() {
        let respuestas = [respuesta(1), respuesta(2), respuesta(3)];
        for f in CONECTADAS_POR_LAURA {
            assert!(fuente_apagada(f, &respuestas, &[]), "{f:?}");
            assert!(
                !fuente_apagada(f, &respuestas, &[f]),
                "{f:?} sigue encendida"
            );
        }
        // Zoom no es de Laura: nunca es "No la usas".
        assert!(!fuente_apagada(Fuente::Zoom, &respuestas, &[]));
    }

    #[test]
    fn el_mapa_vacio_no_dice_que_hay_que_conectar_ni_que_no_hay_fuentes() {
        assert_eq!(
            texto_vacio(&[], &[]),
            "Laura ya conectó estas fuentes. Celia empieza a leerlas con tu primera respuesta."
        );
        assert!(!VACIO.contains("Conecta una"));
        assert!(!VACIO.contains("Aún no hay fuentes"));
        assert!(!VACIO.contains('\u{2014}'));
    }

    #[test]
    fn el_mapa_vacio_tras_apagar_todo_lo_dice_distinto() {
        let respuestas = [respuesta(1), respuesta(2)];
        let texto = texto_vacio(&respuestas, &[]);
        assert_ne!(texto, VACIO);
        assert!(texto.contains("Apagaste"));
        assert!(!texto.contains('\u{2014}'));
        assert_eq!(
            texto_vacio(&[respuesta(1), respuesta(2), respuesta(3)], &[]),
            texto
        );
    }

    #[test]
    fn la_pregunta_de_fuentes_cuenta_como_respondida_aunque_se_haya_saltado() {
        assert!(!fuentes_respondidas(&[]));
        assert!(!fuentes_respondidas(&[respuesta(1), respuesta(2)]));
        assert!(fuentes_respondidas(&[respuesta(1), respuesta(3)]));
    }

    #[test]
    fn miles_usa_punto_como_separador() {
        assert_eq!(miles(12_480), "12.480");
        assert_eq!(miles(1_204), "1.204");
        assert_eq!(miles(186), "186");
        assert_eq!(miles(3), "3");
        assert_eq!(miles(0), "0");
        assert_eq!(miles(1_000_000), "1.000.000");
    }

    #[test]
    fn el_conteo_dice_la_unidad_de_cada_fuente() {
        assert_eq!(
            conteo_texto(Fuente::Gmail, 12_480).as_deref(),
            Some("12.480 correos")
        );
        assert_eq!(
            conteo_texto(Fuente::Drive, 1_204).as_deref(),
            Some("1.204 archivos")
        );
        assert_eq!(
            conteo_texto(Fuente::Reunion, 186).as_deref(),
            Some("186 reuniones")
        );
        assert_eq!(
            conteo_texto(Fuente::Reunion, 1).as_deref(),
            Some("1 reunión")
        );
        assert_eq!(conteo_texto(Fuente::Slack, 3).as_deref(), Some("3 canales"));
        assert_eq!(conteo_texto(Fuente::Slack, 1).as_deref(), Some("1 canal"));
        assert_eq!(
            conteo_texto(Fuente::WhatsApp, 2).as_deref(),
            Some("2 grupos")
        );
        assert_eq!(
            conteo_texto(Fuente::Calendar, 2).as_deref(),
            Some("2 calendarios")
        );
        assert_eq!(conteo_texto(Fuente::Zoom, 0), None);
        assert_eq!(conteo_texto(Fuente::Gmail, 0), None);
    }

    #[test]
    fn unir_y_y_lista_corta_suenan_a_espanol() {
        let a = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(unir_y(&a(&[])), "");
        assert_eq!(unir_y(&a(&["Gmail"])), "Gmail");
        assert_eq!(unir_y(&a(&["Gmail", "Drive"])), "Gmail y Drive");
        assert_eq!(
            unir_y(&a(&["Gmail", "Drive", "Slack"])),
            "Gmail, Drive y Slack"
        );
        assert_eq!(lista_corta(&a(&["a", "b", "c"]), 3), "a, b y c");
        assert_eq!(lista_corta(&a(&["a", "b", "c", "d"]), 3), "a, b, c y 1 más");
        assert_eq!(
            lista_corta(&a(&["a", "b", "c", "d", "e", "f"]), 3),
            "a, b, c y 3 más"
        );
    }

    #[test]
    fn con_fuente_devuelve_una_lista_nueva_sin_repetir() {
        let antes = vec![Fuente::Gmail];
        let despues = con_fuente(&antes, Fuente::Zoom);
        assert_eq!(antes, vec![Fuente::Gmail]);
        assert_eq!(despues, vec![Fuente::Gmail, Fuente::Zoom]);
        assert_eq!(con_fuente(&despues, Fuente::Zoom), despues);
    }

    #[test]
    fn el_mapa_de_andina_arranca_con_las_seis_de_laura_y_zoom_solo_si_se_conecta() {
        let base = fuentes_de_andina(&[]);
        assert_eq!(base.len(), 6);
        assert!(!base.contains(&Fuente::Zoom));
        let con_zoom = fuentes_de_andina(&[Fuente::Zoom, Fuente::Gmail]);
        assert_eq!(con_zoom.len(), 7);
        assert_eq!(con_zoom.last(), Some(&Fuente::Zoom));
        assert_eq!(con_zoom.iter().filter(|f| **f == Fuente::Gmail).count(), 1);
    }

    #[test]
    fn la_disposicion_da_un_lugar_unico_y_ordenado_a_cada_nombre() {
        for medidas in [NORMAL, COMPACTA] {
            let m = completo();
            let d = disponer(&m, medidas);
            let nombres: Vec<&NodoMapa> = m
                .nodos
                .iter()
                .filter(|n| matches!(n.nodo, Nodo::Persona(_) | Nodo::Cliente(_)))
                .collect();
            assert!(nombres.len() >= 10, "se esperaban personas y clientes");
            let mut anterior = 0.0;
            for n in &nombres {
                let y = *d
                    .derecha
                    .get(&n.id)
                    .unwrap_or_else(|| panic!("sin lugar {}", n.id));
                assert!(
                    y > anterior + medidas.fila - 1.0,
                    "{} se pisa con el anterior",
                    n.id
                );
                assert!(y + medidas.fila / 2.0 < d.alto, "{} se sale del mapa", n.id);
                anterior = y;
            }
        }
    }

    #[test]
    fn las_fuentes_tienen_siete_lugares_sin_pisarse() {
        for medidas in [NORMAL, COMPACTA] {
            let d = disponer(&completo(), medidas);
            assert_eq!(d.fuentes.len(), 7);
            for par in d.fuentes.windows(2) {
                assert!(par[1] - par[0] >= medidas.fuente + 4.0, "{par:?}");
            }
            assert!(d.fuentes[0] - medidas.fuente / 2.0 >= CABECERA - 1.0);
            assert!(d.fuentes[6] + medidas.fuente / 2.0 <= d.alto);
        }
    }

    #[test]
    fn todo_nombre_de_un_mapa_parcial_tiene_lugar_en_el_completo() {
        let c = andina();
        let d = disponer(&motor::mapa(&c), NORMAL);
        for conectadas in [
            vec![Fuente::Gmail],
            vec![Fuente::Gmail, Fuente::Drive],
            vec![Fuente::Slack, Fuente::Reunion, Fuente::Calendar],
            fuentes_de_andina(&[Fuente::Zoom]),
        ] {
            let parcial = motor::mapa_parcial(&c, &conectadas);
            for n in &parcial.nodos {
                if matches!(n.nodo, Nodo::Persona(_) | Nodo::Cliente(_)) {
                    assert!(d.derecha.contains_key(&n.id), "{} sin lugar", n.id);
                }
            }
        }
    }

    #[test]
    fn las_hebras_solo_unen_fuentes_con_nombres() {
        let m = completo();
        let d = disponer(&m, NORMAL);
        let hebras = hebras(&m, &d);
        assert!(hebras.len() >= 15, "pocas hebras: {}", hebras.len());
        for h in &hebras {
            assert!(h.de.starts_with("fuente:"), "{}", h.de);
            assert!(
                h.a.starts_with("persona:") || h.a.starts_with("cliente:"),
                "{}",
                h.a
            );
            assert!(h.camino.starts_with("M "));
            assert!(h.grosor >= GROSOR_MIN && h.grosor <= GROSOR_MAX);
        }
        let claves: std::collections::HashSet<_> = hebras.iter().map(|h| h.clave.clone()).collect();
        assert_eq!(claves.len(), hebras.len(), "claves repetidas");
    }

    #[test]
    fn el_camino_es_una_curva_de_la_fuente_al_nombre() {
        assert_eq!(
            camino(38.0, 100.0, 62.0, 200.0),
            "M 38.0 100.0 C 50.0 100.0, 50.0 200.0, 62.0 200.0"
        );
    }

    #[test]
    fn los_vecinos_de_una_fuente_son_nombres_y_al_reves() {
        let m = completo();
        let gmail = m
            .nodos
            .iter()
            .find(|n| n.nodo == Nodo::Fuente(Fuente::Gmail))
            .expect("gmail");
        let vec_gmail = vecinos(&m, &gmail.id);
        assert!(!vec_gmail.is_empty());
        assert!(
            vec_gmail
                .iter()
                .all(|v| v.starts_with("persona:") || v.starts_with("cliente:"))
        );
        let un_nombre = vec_gmail.iter().next().expect("un vecino");
        assert!(vecinos(&m, un_nombre).contains(&gmail.id));
    }

    #[test]
    fn la_frase_de_seleccion_nombra_lo_que_se_cruza() {
        let m = completo();
        let gmail = m
            .nodos
            .iter()
            .find(|n| n.nodo == Nodo::Fuente(Fuente::Gmail))
            .expect("gmail");
        let f = frase_seleccion(&m, &gmail.id);
        assert!(f.starts_with("Gmail se cruza con "), "{f}");
        assert!(f.ends_with('.'));
        let cliente = m
            .nodos
            .iter()
            .find(|n| matches!(n.nodo, Nodo::Cliente(_)))
            .expect("cliente");
        let f = frase_seleccion(&m, &cliente.id);
        assert!(
            f.starts_with(&format!("{} vive en ", cliente.etiqueta)),
            "{f}"
        );
        assert_eq!(frase_seleccion(&m, "no-existe"), "");
        assert!(
            ![f.as_str(), SUGERENCIA]
                .iter()
                .any(|t| t.contains('\u{2014}'))
        );
    }

    #[test]
    fn el_icono_de_cada_ubicacion_sale_de_su_texto() {
        assert_eq!(
            fuente_de_ubicacion("Drive > Finanzas > Hoja de cartera (Reishi, Martín)"),
            Fuente::Drive
        );
        assert_eq!(
            fuente_de_ubicacion("Slack, canal de bodega (Bolete, Diego)"),
            Fuente::Slack
        );
        assert_eq!(
            fuente_de_ubicacion("Actas del comité (Celia)"),
            Fuente::Reunion
        );
        assert_eq!(fuente_de_ubicacion("Correo y WhatsApp"), Fuente::Gmail);
    }

    #[test]
    fn la_animacion_respeta_movimiento_reducido() {
        assert_eq!(retraso_ms(true, 5, true), 0);
        assert_eq!(retraso_ms(false, 5, true), 0);
        assert_eq!(retraso_ms(true, 0, false), RETRASO_BASE);
        assert!(retraso_ms(true, 500, false) <= RETRASO_TOPE);
        assert!(retraso_ms(false, 500, false) <= RETRASO_SUELTO);
    }

    /// Lo que se pinta de verdad: el archivo sin su módulo de pruebas.
    fn codigo_de_la_pagina() -> &'static str {
        include_str!("mapa.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default()
    }

    #[test]
    fn definir_permisos_sale_arriba_en_computadora_y_una_sola_vez() {
        let codigo = codigo_de_la_pagina();
        // Una sola copia: arriba, junto a la introducción, y no solo en teléfono.
        assert_eq!(codigo.matches("texto=\"Definir permisos\"").count(), 1);
        assert!(
            !codigo.contains("solo-telefono"),
            "la copia de arriba no es solo-telefono"
        );
        let boton = codigo
            .find("texto=\"Definir permisos\"")
            .unwrap_or(usize::MAX);
        let mapa = codigo.find("<MapaVivo").unwrap_or(0);
        assert!(boton < mapa, "el botón va antes del mapa");
        let siguiente = codigo.find(SIGUIENTE_PASO).unwrap_or(usize::MAX);
        assert!(siguiente < mapa, "el siguiente paso se lee antes del mapa");
    }

    #[test]
    fn las_ubicaciones_de_las_fuentes_no_llevan_raya_larga() {
        for (_, ubicacion) in ALCANCE {
            assert!(!ubicacion.contains('\u{2014}'));
        }
    }
}
