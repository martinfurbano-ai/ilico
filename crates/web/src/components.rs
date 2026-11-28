//! Componentes compartidos (W1): la base visual de las pantallas.
//!
//! Todo el color sale de las clases y variables de style/main.css; aquí no hay colores fijos.
//! Las firmas del contrato (docs/CONTRATOS.md) se conservan; lo añadido es opcional.

use leptos::{ev, html, portal::Portal, prelude::*};
use leptos_router::hooks::{use_location, use_navigate};
use memoria::model::{Accion, Cita, Cliente, Fuente, TipoAccion, Tono};
use wasm_bindgen::{JsCast, JsValue};

use crate::estado::EstadoApp;
use crate::fondo::SelectorFondo;

/// Variante visual de un botón.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variante {
    Primario,
    Secundario,
    Fantasma,
}

/// Tamaño de un avatar (por defecto, el de 36 px de la hoja de estilos).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TamanoAvatar {
    Pequeno,
    #[default]
    Normal,
    Grande,
}

/// Alto mínimo táctil de 44 px (la hoja de estilos todavía da 42 px a .boton y 41 px a .nav-item).
const ALTO_TACTIL: &str = "min-height: 44px";
const RUTA_PREGUNTALE: &str = "/preguntale";
const ID_VISITA_RESPALDO: &str = "hotel-casa-verde";
const ID_TITULO_APROBACION: &str = "aprobacion-titulo";
const ID_TITULO_MAS: &str = "mas-titulo";
const SELECTOR_ENFOCABLES: &str = "a[href], button:not([disabled]), textarea:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex='-1'])";

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas nativas)
// ---------------------------------------------------------------------------

/// Iniciales de un nombre: primera letra de hasta dos palabras, en mayúscula.
fn iniciales(nombre: &str) -> String {
    nombre
        .split_whitespace()
        .filter_map(|palabra| palabra.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// ¿El enlace de la navegación corresponde a la ruta actual?
fn ruta_activa(pathname: &str, ruta: &str, prefijo: bool) -> bool {
    let actual = match pathname.trim_end_matches('/') {
        "" => "/",
        limpio => limpio,
    };
    if prefijo {
        return actual == ruta || actual.starts_with(&format!("{ruta}/"));
    }
    actual == ruta
}

/// Ruta de "Pregúntale" con la consulta ya codificada. Una consulta vacía no agrega "?q=".
fn ruta_busqueda(consulta: &str, codificar: fn(&str) -> String) -> String {
    let limpia = consulta.trim();
    if limpia.is_empty() {
        return RUTA_PREGUNTALE.to_string();
    }
    format!("{RUTA_PREGUNTALE}?q={}", codificar(limpia))
}

/// Nombre del canal de una acción, para la cabecera del panel.
fn canal(tipo: TipoAccion) -> &'static str {
    match tipo {
        TipoAccion::BorradorCorreo => "Correo",
        TipoAccion::BorradorWhatsApp => "WhatsApp",
        TipoAccion::PedirAprobacion => "Bandeja",
        TipoAccion::AgendarLlamada => "Llamada",
    }
}

/// Texto del botón primario del panel de aprobación.
fn etiqueta_primaria(accion: &Accion) -> String {
    match accion.tipo {
        TipoAccion::BorradorCorreo => "Dejar en borradores de Gmail".to_string(),
        TipoAccion::BorradorWhatsApp => "Dejar listo en WhatsApp".to_string(),
        TipoAccion::PedirAprobacion => format!(
            "Mandar a la Bandeja de {}",
            accion.requiere_si_de.as_deref().unwrap_or("quien decide")
        ),
        TipoAccion::AgendarLlamada => "Dejar la llamada en tu Calendar".to_string(),
    }
}

/// Id del cliente al que apunta "Preparar visita": Casa Verde si existe, si no el primero.
fn id_visita(clientes: &[Cliente]) -> String {
    clientes
        .iter()
        .find(|c| c.nombre.contains("Casa Verde"))
        .or(clientes.first())
        .map(|c| c.id.clone())
        .unwrap_or_else(|| ID_VISITA_RESPALDO.to_string())
}

fn nombre_fuente(fuente: Fuente) -> &'static str {
    match fuente {
        Fuente::Gmail => "Gmail",
        Fuente::WhatsApp => "WhatsApp",
        Fuente::Drive => "Drive",
        Fuente::Calendar => "Calendar",
        Fuente::Slack => "Slack",
        Fuente::Reunion => "Reunión",
        Fuente::Zoom => "Zoom",
    }
}

fn codificar_uri(texto: &str) -> String {
    String::from(js_sys::encode_uri_component(texto))
}

/// Elementos que reciben foco dentro de un contenedor, en orden de documento.
/// Se llama a querySelectorAll por reflexión para no depender de la feature NodeList de web-sys.
fn enfocables(raiz: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(consulta) = js_sys::Reflect::get(raiz, &JsValue::from_str("querySelectorAll")) else {
        return Vec::new();
    };
    let Ok(consulta) = consulta.dyn_into::<js_sys::Function>() else {
        return Vec::new();
    };
    let Ok(lista) = consulta.call1(raiz, &JsValue::from_str(SELECTOR_ENFOCABLES)) else {
        return Vec::new();
    };
    js_sys::Array::from(&lista)
        .iter()
        .filter_map(|v| v.dyn_into::<web_sys::HtmlElement>().ok())
        .collect()
}

// ---------------------------------------------------------------------------
// Íconos (SVG en línea, trazo currentColor)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Forma {
    Inicio,
    Pregunta,
    Mapa,
    Permisos,
    Enfria,
    Visita,
    Descuento,
    Mas,
    Buscar,
    DeFuente(Fuente),
}

/// Ícono decorativo (aria-hidden) o con nombre (role="img" y aria-label) si se pasa "nombre".
#[component]
fn Icono(
    forma: Forma,
    #[prop(optional)] pequeno: bool,
    #[prop(optional)] nombre: Option<String>,
) -> impl IntoView {
    let trazo = match forma {
        Forma::Inicio => {
            view! { <path d="M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z" /> }
                .into_any()
        }
        Forma::Pregunta => view! {
            <path d="M11 3l1.9 5.1L18 10l-5.1 1.9L11 17l-1.9-5.1L4 10l5.1-1.9z" />
            <path d="M18.5 16v4M16.5 18h4" />
        }
        .into_any(),
        Forma::Mapa => view! {
            <circle cx="6" cy="7" r="2.2" />
            <circle cx="18" cy="6" r="2.2" />
            <circle cx="12" cy="18" r="2.2" />
            <path d="M8.2 7h7.6M7.2 8.9l3.6 7.2M16.8 8l-3.6 8" />
        }
        .into_any(),
        Forma::Permisos => view! {
            <path d="M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6z" />
            <path d="M9.5 12l2 2 3.5-4" />
        }
        .into_any(),
        Forma::Enfria => view! {
            <path d="M12 3v18M4.2 7.5l15.6 9M19.8 7.5l-15.6 9" />
            <path d="M9.5 4.5L12 6.5l2.5-2M9.5 19.5L12 17.5l2.5 2" />
        }
        .into_any(),
        Forma::Visita => view! {
            <path d="M12 21s7-6 7-11a7 7 0 0 0-14 0c0 5 7 11 7 11z" />
            <circle cx="12" cy="10" r="2.5" />
        }
        .into_any(),
        Forma::Descuento => view! {
            <path d="M19 5L5 19" />
            <circle cx="7" cy="7" r="2.2" />
            <circle cx="17" cy="17" r="2.2" />
        }
        .into_any(),
        Forma::Mas => view! {
            <circle cx="5" cy="12" r="1.2" />
            <circle cx="12" cy="12" r="1.2" />
            <circle cx="19" cy="12" r="1.2" />
        }
        .into_any(),
        Forma::Buscar => view! {
            <circle cx="11" cy="11" r="6.5" />
            <path d="M16 16l4.5 4.5" />
        }
        .into_any(),
        Forma::DeFuente(Fuente::Gmail) => view! {
            <rect x="3" y="5" width="18" height="14" rx="2" />
            <path d="M3 7l9 6 9-6" />
        }
        .into_any(),
        Forma::DeFuente(Fuente::WhatsApp) => view! {
            <path d="M4 20l1.4-4.2A8 8 0 1 1 8.2 18.7z" />
        }
        .into_any(),
        Forma::DeFuente(Fuente::Drive) => view! {
            <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
        }
        .into_any(),
        Forma::DeFuente(Fuente::Calendar) => view! {
            <rect x="3" y="5" width="18" height="16" rx="2" />
            <path d="M3 10h18M8 3v4M16 3v4" />
        }
        .into_any(),
        Forma::DeFuente(Fuente::Slack) => view! {
            <path d="M9.5 4L7.5 20M16.5 4l-2 16M4 9h16M3.5 15h16" />
        }
        .into_any(),
        Forma::DeFuente(Fuente::Reunion) => view! {
            <rect x="9" y="3" width="6" height="11" rx="3" />
            <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
        }
        .into_any(),
        Forma::DeFuente(Fuente::Zoom) => view! {
            <rect x="3" y="6" width="12" height="12" rx="2" />
            <path d="M15 10l6-3v10l-6-3" />
        }
        .into_any(),
    };
    let estilo = pequeno.then_some("width: 14px; height: 14px");
    view! {
        <svg
            class="nav-icono"
            style=estilo
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.6"
            stroke-linecap="round"
            stroke-linejoin="round"
            role=nombre.as_ref().map(|_| "img")
            aria-label=nombre.clone()
            aria-hidden=nombre.is_none().then_some("true")
        >
            {trazo}
        </svg>
    }
}

// ---------------------------------------------------------------------------
// Piezas básicas
// ---------------------------------------------------------------------------

#[component]
pub fn Encabezado(
    etiqueta: String,
    titulo: String,
    #[prop(optional)] bajada: Option<String>,
) -> impl IntoView {
    view! {
        <header class="encabezado subir">
            <span class="etiqueta">{etiqueta}</span>
            <h1 class="titulo-xl">{titulo}</h1>
            {bajada.map(|b| view! { <p class="bajada">{b}</p> })}
        </header>
    }
}

#[component]
pub fn Tarjeta(#[prop(optional)] titulo: Option<String>, children: Children) -> impl IntoView {
    let nombre = titulo.clone();
    view! {
        <section class="tarjeta subir" aria-label=nombre>
            {titulo.map(|t| view! { <h2 class="titulo-m">{t}</h2> })}
            {children()}
        </section>
    }
}

#[component]
pub fn Etiqueta(texto: String) -> impl IntoView {
    view! { <span class="etiqueta">{texto}</span> }
}

/// Botón real. "texto" acepta un String o una señal (por ejemplo, para cambiar de etiqueta).
/// Opcional: "deshabilitado" (señal o bool).
#[component]
pub fn Boton(
    #[prop(into)] texto: Signal<String>,
    variante: Variante,
    al_hacer_clic: Callback<()>,
    #[prop(optional, into)] deshabilitado: Signal<bool>,
) -> impl IntoView {
    let clase = match variante {
        Variante::Primario => "boton boton-primario",
        Variante::Secundario => "boton boton-secundario",
        Variante::Fantasma => "boton boton-fantasma",
    };
    view! {
        <button
            type="button"
            class=clase
            style=ALTO_TACTIL
            disabled=move || deshabilitado.get()
            on:click=move |_| al_hacer_clic.run(())
        >
            {move || texto.get()}
        </button>
    }
}

/// Punto de color y texto, sin píldora.
#[component]
pub fn Estado(texto: String, tono: Tono) -> impl IntoView {
    let clase = match tono {
        Tono::Bien => "estado estado-bien",
        Tono::Atencion => "estado estado-atencion",
        Tono::Riesgo => "estado estado-riesgo",
        Tono::Neutro => "estado",
    };
    view! { <span class=clase>{texto}</span> }
}

/// Avatar con iniciales. Los honguitos (agente = true) usan el orbe de color.
#[component]
pub fn Avatar(
    nombre: String,
    agente: bool,
    #[prop(optional)] tamano: TamanoAvatar,
) -> impl IntoView {
    let clase = format!(
        "avatar{}{}",
        if agente { " avatar-agente" } else { "" },
        if tamano == TamanoAvatar::Grande {
            " avatar-l"
        } else {
            ""
        }
    );
    let estilo =
        (tamano == TamanoAvatar::Pequeno).then_some("width: 28px; height: 28px; font-size: 12px");
    view! {
        <span class=clase style=estilo role="img" aria-label=nombre.clone()>
            {iniciales(&nombre)}
        </span>
    }
}

/// Fila de lista: título y subtítulo a la izquierda, acción (children) a la derecha.
#[component]
pub fn Fila(titulo: String, subtitulo: String, children: Children) -> impl IntoView {
    view! {
        <div class="fila">
            <div class="fila-cuerpo">
                <span class="fila-titulo">{titulo}</span>
                <span class="fila-sub">{subtitulo}</span>
            </div>
            {children()}
        </div>
    }
}

/// Un honguito está trabajando: orbe que respira, texto y puntos.
/// Firma: Pensando(texto: String).
#[component]
pub fn Pensando(texto: String) -> impl IntoView {
    view! {
        <div class="pensando" role="status" aria-live="polite">
            <span class="orbe orbe-pensando" aria-hidden="true"></span>
            <span>{texto}</span>
            <span class="pensando-puntos" aria-hidden="true">
                <span></span>
                <span></span>
                <span></span>
            </span>
        </div>
    }
}

/// Indicador clave (KPI) en su propia tarjeta de vidrio: etiqueta, cifra grande y nota con estado.
/// Firma: Cifra(valor: String, etiqueta: String, nota: Option<String> (opcional), tono: Tono (opcional, Neutro)).
#[component]
pub fn Cifra(
    valor: String,
    etiqueta: String,
    #[prop(optional)] nota: Option<String>,
    #[prop(default = Tono::Neutro)] tono: Tono,
) -> impl IntoView {
    view! {
        <div class="tarjeta subir">
            <span class="etiqueta">{etiqueta}</span>
            <span class="cifra">{valor}</span>
            {nota.map(|n| view! { <Estado texto=n tono=tono /> })}
        </div>
    }
}

// ---------------------------------------------------------------------------
// Fuentes
// ---------------------------------------------------------------------------

/// Letras mínimas para que una palabra cuente al comparar ubicación y detalle.
const LETRAS_MINIMAS_PALABRA: usize = 3;
/// Cuántas palabras iniciales iguales bastan para decir que el detalle repite la ubicación.
const PALABRAS_DE_INICIO: usize = 3;

/// Minúscula y sin tilde: "Ríos" y "RIOS" son la misma palabra.
fn sin_tilde(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        otra => otra,
    }
}

/// Las palabras de un texto, en minúscula y sin tildes, en el orden en que aparecen.
fn palabras_normales(texto: &str) -> Vec<String> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| {
            p.chars()
                .flat_map(char::to_lowercase)
                .map(sin_tilde)
                .collect()
        })
        .collect()
}

/// Solo las palabras que dicen algo (tres letras o más).
fn palabras_significativas(palabras: &[String]) -> Vec<&String> {
    palabras
        .iter()
        .filter(|p| p.chars().count() >= LETRAS_MINIMAS_PALABRA)
        .collect()
}

/// El detalle mono de una cita solo se muestra si dice algo nuevo. Se compara por palabras:
/// se oculta si todas las suyas ya están en la ubicación (o al revés), o si ambos empiezan igual.
fn detalle_visible(ubicacion: &str, detalle: &str) -> Option<String> {
    let propio = palabras_normales(detalle);
    if propio.is_empty() {
        return None;
    }
    let visible = Some(detalle.trim().to_string());
    let de_ubicacion = palabras_normales(ubicacion);
    let sig_ubicacion = palabras_significativas(&de_ubicacion);
    if sig_ubicacion.is_empty() {
        return visible;
    }
    let sig_detalle = palabras_significativas(&propio);
    let detalle_ya_dicho =
        !sig_detalle.is_empty() && sig_detalle.iter().all(|p| sig_ubicacion.contains(p));
    let ubicacion_ya_dicha = sig_ubicacion.iter().all(|p| sig_detalle.contains(p));
    let mismo_inicio = propio.len() >= PALABRAS_DE_INICIO
        && de_ubicacion.len() >= PALABRAS_DE_INICIO
        && propio[..PALABRAS_DE_INICIO] == de_ubicacion[..PALABRAS_DE_INICIO];
    if detalle_ya_dicho || ubicacion_ya_dicha || mismo_inicio {
        return None;
    }
    visible
}

/// Una cita: ícono de la fuente, ubicación y, en mono, el detalle (minuto, página, fragmento).
#[component]
pub fn ChipFuente(cita: Cita) -> impl IntoView {
    let nombre = nombre_fuente(cita.fuente);
    let detalle = detalle_visible(&cita.ubicacion, &cita.detalle);
    view! {
        <span class="chip-fuente">
            <Icono forma=Forma::DeFuente(cita.fuente) pequeno=true nombre=nombre.to_string() />
            <span>{cita.ubicacion}</span>
            {detalle.map(|d| view! { <span class="mono">{d}</span> })}
        </span>
    }
}

/// Bloque "De dónde salió": la lista de fuentes de una respuesta o de una acción.
#[component]
pub fn DeDondeSalio(citas: Vec<Cita>) -> impl IntoView {
    if citas.is_empty() {
        return ().into_any();
    }
    view! {
        <div class="pila">
            <h3 class="titulo-s">"De dónde salió"</h3>
            <div class="fuentes">
                {citas.into_iter().map(|c| view! { <ChipFuente cita=c /> }).collect_view()}
            </div>
        </div>
    }
    .into_any()
}

// ---------------------------------------------------------------------------
// Hoja modal (velo + panel), base del panel de aprobación y del menú "Más"
// ---------------------------------------------------------------------------

/// Hoja modal: velo y panel de vidrio. Escape y clic en el velo cierran, el foco entra al
/// abrir, se queda dentro con Tab y vuelve al elemento anterior al cerrar.
/// "etiquetado_por" es el id del encabezado que nombra el diálogo.
#[component]
fn Hoja(
    etiquetado_por: &'static str,
    al_cerrar: Callback<()>,
    children: Children,
) -> impl IntoView {
    let panel = NodeRef::<html::Div>::new();
    let previo = StoredValue::new_local(document().active_element());

    Effect::new(move |_| {
        if let Some(el) = panel.get() {
            let _ = el.focus();
        }
    });
    on_cleanup(move || {
        previo.try_with_value(|anterior| {
            let destino = anterior
                .as_ref()
                .and_then(|el| el.clone().dyn_into::<web_sys::HtmlElement>().ok());
            if let Some(destino) = destino {
                let _ = destino.focus();
            }
        });
    });
    let _escape = window_event_listener(ev::keydown, move |e| {
        if e.key() == "Escape" {
            al_cerrar.run(());
        }
    });

    // Tab no se sale del panel: del último vuelve al primero y al revés.
    let al_teclear = move |e: ev::KeyboardEvent| {
        if e.key() != "Tab" {
            return;
        }
        let Some(raiz) = panel.get_untracked() else {
            return;
        };
        let lista = enfocables(&raiz);
        let (Some(primero), Some(ultimo)) = (lista.first(), lista.last()) else {
            e.prevent_default();
            return;
        };
        let activo = document().active_element();
        let es = |otro: &JsValue| {
            activo
                .as_ref()
                .is_some_and(|a| a.unchecked_ref::<JsValue>() == otro)
        };
        if e.shift_key() && (es(raiz.unchecked_ref()) || es(primero.unchecked_ref())) {
            e.prevent_default();
            let _ = ultimo.focus();
        } else if !e.shift_key() && es(ultimo.unchecked_ref()) {
            e.prevent_default();
            let _ = primero.focus();
        }
    };

    view! {
        <div class="velo" aria-hidden="true" on:click=move |_| al_cerrar.run(())></div>
        <div
            class="panel"
            role="dialog"
            aria-modal="true"
            aria-labelledby=etiquetado_por
            tabindex="-1"
            style="outline: none"
            node_ref=panel
            on:keydown=al_teclear
        >
            // El vidrio vive en el casco fijo; el scroll va adentro para que el borde no se corte.
            <div class="panel-desplazable">{children()}</div>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Panel de aprobación
// ---------------------------------------------------------------------------

/// Panel lateral (hoja inferior en teléfono) donde Sofía revisa lo que preparó un honguito.
/// Va por Portal al body: el vidrio de las tarjetas (backdrop-filter) atraparía un panel fijo.
/// Nota: "Corregir" edita el texto solo en el panel; al_aprobar entrega únicamente el id.
#[component]
pub fn PanelAprobacion(
    accion: Accion,
    al_aprobar: Callback<String>,
    al_descartar: Callback<String>,
    al_cerrar: Callback<()>,
) -> impl IntoView {
    view! {
        <Portal>
            <CuerpoAprobacion
                accion=accion.clone()
                al_aprobar=al_aprobar
                al_descartar=al_descartar
                al_cerrar=al_cerrar
            />
        </Portal>
    }
}

#[component]
fn CuerpoAprobacion(
    accion: Accion,
    al_aprobar: Callback<String>,
    al_descartar: Callback<String>,
    al_cerrar: Callback<()>,
) -> impl IntoView {
    let editando = RwSignal::new(false);
    let texto = RwSignal::new(accion.cuerpo.clone());
    let area = NodeRef::<html::Textarea>::new();
    Effect::new(move |_| {
        if editando.get()
            && let Some(el) = area.get()
        {
            let _ = el.focus();
        }
    });

    let cabecera = format!("{} · {}", accion.agente, canal(accion.tipo));
    let primaria = etiqueta_primaria(&accion);
    let id_aprobar = accion.id.clone();
    let id_descartar = accion.id.clone();
    let etiqueta_corregir = Signal::derive(move || {
        if editando.get() {
            "Listo con los cambios".to_string()
        } else {
            "Corregir".to_string()
        }
    });

    view! {
        <Hoja etiquetado_por=ID_TITULO_APROBACION al_cerrar=al_cerrar>
            <div class="fila-h">
                <Avatar nombre=accion.agente.clone() agente=true tamano=TamanoAvatar::Grande />
                <div class="fila-cuerpo">
                    <span class="etiqueta">{cabecera}</span>
                    <span class="texto-3">"Espera tu sí"</span>
                </div>
                <Boton
                    texto="Cerrar".to_string()
                    variante=Variante::Fantasma
                    al_hacer_clic=al_cerrar
                />
            </div>
            <h2 class="titulo-m" id=ID_TITULO_APROBACION>
                {accion.asunto.clone()}
            </h2>
            <dl class="campo">
                <dt>"Para"</dt>
                <dd>{accion.para.clone()}</dd>
                <dt>"Canal"</dt>
                <dd>{canal(accion.tipo)}</dd>
            </dl>
            {move || {
                if editando.get() {
                    view! {
                        <div class="entrada">
                            <textarea
                                rows="10"
                                aria-label="Cuerpo del borrador"
                                node_ref=area
                                prop:value=move || texto.get()
                                on:input=move |e| texto.set(event_target_value(&e))
                            ></textarea>
                        </div>
                    }
                    .into_any()
                } else {
                    view! { <div class="borrador">{move || texto.get()}</div> }.into_any()
                }
            }}
            <DeDondeSalio citas=accion.fuentes.clone() />
            <div class="panel-acciones">
            <div class="fila-h">
                <Boton
                    texto=primaria
                    variante=Variante::Primario
                    al_hacer_clic=Callback::new(move |_| al_aprobar.run(id_aprobar.clone()))
                />
                <Boton
                    texto=etiqueta_corregir
                    variante=Variante::Secundario
                    al_hacer_clic=Callback::new(move |_| editando.update(|e| *e = !*e))
                />
                <Boton
                    texto="Descartar".to_string()
                    variante=Variante::Fantasma
                    al_hacer_clic=Callback::new(move |_| al_descartar.run(id_descartar.clone()))
                />
            </div>
            <p class="texto-3">"Nada sale sin tu sí."</p>
            </div>
        </Hoja>
    }
}

// ---------------------------------------------------------------------------
// Cascarón de la app
// ---------------------------------------------------------------------------

struct Destino {
    etiqueta: &'static str,
    ruta: &'static str,
    prefijo: bool,
    forma: Forma,
}

const DESTINOS: [Destino; 7] = [
    Destino {
        etiqueta: "Inicio",
        ruta: "/inicio",
        prefijo: false,
        forma: Forma::Inicio,
    },
    Destino {
        etiqueta: "Pregúntale a tu cerebro",
        ruta: RUTA_PREGUNTALE,
        prefijo: false,
        forma: Forma::Pregunta,
    },
    Destino {
        etiqueta: "Mapa",
        ruta: "/mapa",
        prefijo: false,
        forma: Forma::Mapa,
    },
    Destino {
        etiqueta: "Permisos",
        ruta: "/permisos",
        prefijo: false,
        forma: Forma::Permisos,
    },
    Destino {
        etiqueta: "Clientes que se enfrían",
        ruta: "/enfriandose",
        prefijo: false,
        forma: Forma::Enfria,
    },
    Destino {
        etiqueta: "Preparar visita",
        ruta: "/visita",
        prefijo: true,
        forma: Forma::Visita,
    },
    Destino {
        etiqueta: "Descuentos",
        ruta: "/descuento",
        prefijo: false,
        forma: Forma::Descuento,
    },
];

/// Destinos de la barra inferior del teléfono (el quinto, "Más", abre una hoja).
const BARRA: [(&str, &str, Forma); 4] = [
    ("Inicio", "/inicio", Forma::Inicio),
    ("Pregúntale", RUTA_PREGUNTALE, Forma::Pregunta),
    ("Mapa", "/mapa", Forma::Mapa),
    ("Clientes", "/enfriandose", Forma::Enfria),
];

/// Destinos que viven bajo "Más" en el teléfono.
const EN_MAS: [usize; 3] = [3, 5, 6];

const EQUIPO: [(&str, &str); 4] = [
    ("Celia", "Jefa de gabinete"),
    ("Truffle", "Ventas"),
    ("Reishi", "Finanzas"),
    ("Bolete", "Operaciones"),
];

fn href_destino(destino: &Destino, id_visita: &str) -> String {
    if destino.ruta == "/visita" {
        return format!("/visita/{id_visita}");
    }
    destino.ruta.to_string()
}

/// Enlace de navegación de la barra lateral o de la hoja "Más".
fn enlace_nav(
    destino: &'static Destino,
    id_visita: &str,
    pathname: Memo<String>,
    al_navegar: Callback<()>,
) -> impl IntoView + use<> {
    let href = href_destino(destino, id_visita);
    view! {
        <a
            class="nav-item"
            href=href
            style=ALTO_TACTIL
            aria-current=move || ruta_activa(&pathname.get(), destino.ruta, destino.prefijo).then_some("page")
            on:click=move |_| al_navegar.run(())
        >
            <Icono forma=destino.forma />
            <span>{destino.etiqueta}</span>
        </a>
    }
}

/// Marco de todas las pantallas: barra lateral (escritorio) o inferior (teléfono),
/// barra superior con buscador y selector de fondo, y el contenido.
#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    let pathname = use_location().pathname;
    let navegar = use_navigate();
    let visita = use_context::<EstadoApp>()
        .map(|e| e.corpus.with_value(|c| id_visita(&c.clientes)))
        .unwrap_or_else(|| ID_VISITA_RESPALDO.to_string());

    let consulta = RwSignal::new(String::new());
    let mas_abierto = RwSignal::new(false);
    let cerrar_mas = Callback::new(move |_| mas_abierto.set(false));
    Effect::new(move |_| {
        pathname.track();
        mas_abierto.set(false);
    });

    let al_buscar = move |e: ev::SubmitEvent| {
        e.prevent_default();
        let ruta = ruta_busqueda(&consulta.get_untracked(), codificar_uri);
        consulta.set(String::new());
        navegar(&ruta, Default::default());
    };

    let sin_accion = Callback::new(|_| {});
    let enlaces = DESTINOS
        .iter()
        .map(|d| enlace_nav(d, &visita, pathname, sin_accion))
        .collect_view();
    let equipo = EQUIPO
        .iter()
        .map(|(nombre, rol)| {
            view! {
                <div class="nav-item" role="listitem" style=ALTO_TACTIL>
                    <Avatar nombre=nombre.to_string() agente=true tamano=TamanoAvatar::Pequeno />
                    <span class="fila-cuerpo">
                        <span>{*nombre}</span>
                        <span class="texto-3">{*rol}</span>
                    </span>
                </div>
            }
        })
        .collect_view();
    let barra = BARRA
        .iter()
        .map(|(etiqueta, ruta, forma)| {
            view! {
                <a
                    href=*ruta
                    aria-current=move || ruta_activa(&pathname.get(), ruta, false).then_some("page")
                >
                    <Icono forma=*forma />
                    <span>{*etiqueta}</span>
                </a>
            }
        })
        .collect_view();
    let en_mas = move || {
        pathname.with(|p| {
            EN_MAS
                .iter()
                .any(|&i| ruta_activa(p, DESTINOS[i].ruta, DESTINOS[i].prefijo))
        })
    };
    let alternar_mas = move |e: ev::MouseEvent| {
        e.prevent_default();
        mas_abierto.update(|a| *a = !*a);
    };
    let teclear_mas = move |e: ev::KeyboardEvent| {
        if e.key() == " " {
            e.prevent_default();
            mas_abierto.update(|a| *a = !*a);
        }
    };

    view! {
        <div class="app">
            <nav class="lateral" aria-label="Principal">
                <div class="marca">
                    <span class="marca-punto" aria-hidden="true"></span>
                    <span>"Andina"</span>
                </div>
                {enlaces}
                <p class="etiqueta nav-titulo" id="titulo-equipo">"Tu equipo"</p>
                <div role="list" aria-labelledby="titulo-equipo">{equipo}</div>
            </nav>
            <div class="principal">
                <header class="superior">
                    <form
                        class="buscador"
                        role="search"
                        style="min-width: 0"
                        on:submit=al_buscar
                    >
                        <Icono forma=Forma::Buscar />
                        <input
                            type="search"
                            name="q"
                            autocomplete="off"
                            enterkeyhint="search"
                            style="min-width: 0"
                            placeholder="Pregúntale"
                            aria-label="Pregúntale a tu cerebro"
                            prop:value=move || consulta.get()
                            on:input=move |e| consulta.set(event_target_value(&e))
                        />
                    </form>
                    <div class="fila-h" style="margin-left: auto; flex-wrap: nowrap">
                        <SelectorFondo />
                        <Avatar nombre="Sofía".to_string() agente=false />
                    </div>
                </header>
                <main class="contenido">
                    {children()}
                    <footer>
                        <p class="texto-3">"Datos de ejemplo de una empresa ficticia."</p>
                    </footer>
                </main>
            </div>
            <nav class="barra-inferior" aria-label="Navegación">
                {barra}
                <a
                    href="/permisos"
                    role="button"
                    aria-haspopup="dialog"
                    aria-expanded=move || mas_abierto.get().to_string()
                    aria-current=move || en_mas().then_some("page")
                    on:click=alternar_mas
                    on:keydown=teclear_mas
                >
                    <Icono forma=Forma::Mas />
                    <span>"Más"</span>
                </a>
            </nav>
            <Show when=move || mas_abierto.get()>
                {
                    let visita = visita.clone();
                    view! {
                        <Hoja etiquetado_por=ID_TITULO_MAS al_cerrar=cerrar_mas>
                            <h2 class="titulo-m" id=ID_TITULO_MAS>"Más"</h2>
                            <div class="pila">
                                {EN_MAS
                                    .iter()
                                    .map(|&i| enlace_nav(&DESTINOS[i], &visita, pathname, cerrar_mas))
                                    .collect_view()}
                            </div>
                            <Boton
                                texto="Cerrar".to_string()
                                variante=Variante::Secundario
                                al_hacer_clic=cerrar_mas
                            />
                        </Hoja>
                    }
                }
            </Show>
        </div>
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn detalle_visible_oculta_lo_que_repite_la_ubicacion() {
        use super::detalle_visible;
        assert_eq!(
            detalle_visible(
                "Tu forma de escribir, aprendida de 340 correos",
                "Tu forma de escribir"
            ),
            None
        );
        assert_eq!(
            detalle_visible("Tu forma de escribir", "TU FORMA, DE ESCRIBIR."),
            None
        );
        assert_eq!(detalle_visible("Tu forma", "Tu forma de escribir"), None);
        assert_eq!(
            detalle_visible("Reunión de ventas", "min 14:20"),
            Some("min 14:20".to_string())
        );
        assert_eq!(detalle_visible("Reunión", "   "), None);
        assert_eq!(detalle_visible("Reunión", ""), None);
    }

    #[test]
    fn detalle_visible_oculta_el_detalle_de_la_llamada_con_paula() {
        use super::detalle_visible;
        assert_eq!(
            detalle_visible(
                "Llamada con Paula Ríos",
                "Llamada con Paula, 23 de noviembre (minuto 14)"
            ),
            None
        );
    }

    #[test]
    fn detalle_visible_compara_por_palabras_sin_tildes_ni_mayusculas() {
        use super::detalle_visible;
        assert_eq!(
            detalle_visible(
                "Acta del comité de precios, 12 de noviembre",
                "COMITE de Precios"
            ),
            None
        );
        assert_eq!(
            detalle_visible("Tu forma de escribir aprendida", "escribir, forma"),
            None
        );
        assert_eq!(
            detalle_visible("Llamada con Paula Ríos", "Minuto 14 de la llamada"),
            Some("Minuto 14 de la llamada".to_string())
        );
    }

    #[test]
    fn detalle_visible_se_queda_si_la_ubicacion_no_dice_nada() {
        use super::detalle_visible;
        assert_eq!(
            detalle_visible("", "minuto 14"),
            Some("minuto 14".to_string())
        );
        assert_eq!(
            detalle_visible("(2)", "  minuto 14  "),
            Some("minuto 14".to_string())
        );
        assert_eq!(detalle_visible("", ""), None);
    }

    use super::*;
    use memoria::fecha::Fecha;
    use memoria::model::Etapa;

    fn cliente(id: &str, nombre: &str) -> Cliente {
        Cliente {
            id: id.to_string(),
            nombre: nombre.to_string(),
            segmento: "Hoteles".to_string(),
            contacto: "Ana".to_string(),
            contacto_rol: "Compras".to_string(),
            ciudad: "Bogotá".to_string(),
            canal_preferido: Fuente::Gmail,
            etapa: Etapa::Contacto,
            valor: 0,
            ultimo_contacto: Fecha::new(2026, 11, 1),
            nuestro: false,
        }
    }

    fn accion(tipo: TipoAccion, requiere: Option<&str>) -> Accion {
        Accion {
            id: "a1".to_string(),
            tipo,
            agente: "Truffle".to_string(),
            para: "Paula".to_string(),
            asunto: "Asunto".to_string(),
            cuerpo: "Cuerpo".to_string(),
            fuentes: Vec::new(),
            requiere_si_de: requiere.map(str::to_string),
        }
    }

    fn sin_codificar(s: &str) -> String {
        s.replace(' ', "%20")
    }

    #[test]
    fn iniciales_toma_hasta_dos_palabras() {
        assert_eq!(iniciales("Sofía"), "S");
        assert_eq!(iniciales("Sofía Mejía"), "SM");
        assert_eq!(iniciales("  laura   de la  vega "), "LD");
        assert_eq!(iniciales(""), "");
    }

    #[test]
    fn ruta_activa_exacta_y_por_prefijo() {
        assert!(ruta_activa("/mapa", "/mapa", false));
        assert!(!ruta_activa("/mapa/otro", "/mapa", false));
        assert!(ruta_activa("/visita/hotel-casa-verde", "/visita", true));
        assert!(ruta_activa("/visita", "/visita", true));
        assert!(!ruta_activa("/visitante", "/visita", true));
        assert!(ruta_activa("/mapa/", "/mapa", false));
    }

    #[test]
    fn ruta_busqueda_ignora_consulta_vacia_y_codifica() {
        assert_eq!(ruta_busqueda("", sin_codificar), "/preguntale");
        assert_eq!(ruta_busqueda("   ", sin_codificar), "/preguntale");
        assert_eq!(
            ruta_busqueda(" deuda de Café Altura ", sin_codificar),
            "/preguntale?q=deuda%20de%20Café%20Altura"
        );
    }

    #[test]
    fn canal_por_tipo() {
        assert_eq!(canal(TipoAccion::BorradorCorreo), "Correo");
        assert_eq!(canal(TipoAccion::BorradorWhatsApp), "WhatsApp");
        assert_eq!(canal(TipoAccion::PedirAprobacion), "Bandeja");
        assert_eq!(canal(TipoAccion::AgendarLlamada), "Llamada");
    }

    #[test]
    fn etiqueta_primaria_segun_tipo() {
        assert_eq!(
            etiqueta_primaria(&accion(TipoAccion::BorradorCorreo, None)),
            "Dejar en borradores de Gmail"
        );
        assert_eq!(
            etiqueta_primaria(&accion(TipoAccion::BorradorWhatsApp, None)),
            "Dejar listo en WhatsApp"
        );
        assert_eq!(
            etiqueta_primaria(&accion(TipoAccion::PedirAprobacion, Some("Martín"))),
            "Mandar a la Bandeja de Martín"
        );
        assert_eq!(
            etiqueta_primaria(&accion(TipoAccion::PedirAprobacion, None)),
            "Mandar a la Bandeja de quien decide"
        );
        assert_eq!(
            etiqueta_primaria(&accion(TipoAccion::AgendarLlamada, None)),
            "Dejar la llamada en tu Calendar"
        );
    }

    #[test]
    fn id_visita_prefiere_casa_verde_y_cae_al_primero() {
        let lista = vec![
            cliente("c1", "Café Altura"),
            cliente("c2", "Hotel Casa Verde"),
        ];
        assert_eq!(id_visita(&lista), "c2");
        let sin = vec![cliente("c1", "Café Altura")];
        assert_eq!(id_visita(&sin), "c1");
        assert_eq!(id_visita(&[]), "hotel-casa-verde");
    }
}
