//! Pantalla Permisos (W4): la frontera entre áreas.
//!
//! Celia propone seis reglas, Sofía ajusta el nivel, el dueño de cada dato dice sí (aquí se
//! simula desde su Bandeja) y Amanita deja cada lectura en el registro. Todo el color sale de
//! las clases de main.css; la lógica pura vive arriba y tiene pruebas nativas.

use std::time::Duration;

use leptos::{html, prelude::*};
use leptos_router::hooks::{use_navigate, use_query_map};
use memoria::model::{Area, Auditoria, EstadoRegla, Nivel, Persona, ReglaCompartir, Tono};
use memoria::permisos::{aprobar, nivel_para, rechazar, registro_auditoria, reglas_propuestas};
use wasm_bindgen::JsCast;
use web_sys::{ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};

use super::mapa::movimiento_reducido;
use crate::components::{
    AppShell, Avatar, Boton, Encabezado, Estado, Pensando, TamanoAvatar, Tarjeta, Variante,
};
use crate::estado::EstadoApp;

// Lo que tarda el "sí" simulado del dueño del dato (compartido con Descuento).
use crate::estado::ESPERA_BANDEJA_MS;
/// Id de la persona que es Sofía en el corpus: sus reglas no pasan por la Bandeja de nadie.
const ID_SOFIA: &str = "sofia";
const RUTA_SIGUIENTE: &str = "/primer-dia";
const RUTA_DESCUENTO: &str = "/descuento";
/// Valor de `?desde=` con el que /descuento manda a Sofía a aprobar la cartera.
const DESDE_DESCUENTO: &str = "descuento";
/// Texto del botón para quien llegó desde /descuento.
const TEXTO_VOLVER_A_DESCUENTO: &str = "Volver a Descuento";
/// Texto del botón cuando la cartera queda aprobada y no se llegó desde /descuento.
const TEXTO_VER_DESCUENTO: &str = "Ver el descuento de Café Altura";
/// Lo que Ventas lee de la cartera de Finanzas, para emparejar con `nivel_para`.
const DATO_CARTERA: &str = "cartera";
/// Texto que recibe el foco por código: no dibuja aro.
const SIN_ARO: &str = "outline: none";
/// Id de la regla de la cartera: es la primera de la lista y la que abre el camino a /descuento.
const ID_REGLA_CARTERA: &str = "fin-ventas-cartera";
/// Texto del botón primario de "Tu avance" mientras no hay ninguna regla resuelta.
const TEXTO_EMPEZAR: &str = "Empezar por Cartera por cliente";
/// Id del bloque con el aviso y el botón a Descuento: a donde se lleva la vista al llegar el sí del dueño.
const ID_ANCLA_AVISO: &str = "aviso-permisos";
/// Aviso al cancelar el reinicio (con Cancelar o con Escape).
const AVISO_REINICIO_CANCELADO: &str = "Sigues donde estabas: tus decisiones se quedan.";
/// Pregunta de confirmación de "Volver a empezar", en lenguaje simple.
const TEXTO_CONFIRMAR_REINICIO: &str = "¿Volver a empezar? Las seis reglas quedan pendientes y se borran las acciones que aprobaste o descartaste. Tus respuestas de la entrevista se quedan.";
/// Aviso tras el reinicio.
const AVISO_REINICIO: &str = "Volvimos al principio: las seis reglas esperan tu decisión y se borraron las acciones que habías aprobado o descartado.";

/// Suave, salvo que la persona pida menos movimiento.
fn comportamiento_scroll(reducido: bool) -> ScrollBehavior {
    if reducido {
        ScrollBehavior::Auto
    } else {
        ScrollBehavior::Smooth
    }
}

/// Lleva la vista al elemento, por arriba (la clase `ancla-resultado` deja margen bajo la barra fija).
fn desplazar_a(el: &web_sys::Element) {
    let opciones = ScrollIntoViewOptions::new();
    opciones.set_behavior(comportamiento_scroll(movimiento_reducido()));
    opciones.set_block(ScrollLogicalPosition::Start);
    el.scroll_into_view_with_scroll_into_view_options(&opciones);
}

/// Foco sin que el navegador salte: el desplazamiento ya lo hizo `desplazar_a`.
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

/// Lleva la vista a la regla con ese id y le da el foco (para teclado y lector de pantalla).
fn ir_a_regla(id: &str) {
    let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(&ancla_de_regla(id)))
    else {
        return;
    };
    desplazar_a(&el);
    if let Ok(el) = el.dyn_into::<web_sys::HtmlElement>() {
        enfocar_sin_saltar(&el);
    }
}

/// Escape cierra la confirmación en línea, pero solo si está abierta.
fn cierra_la_confirmacion(tecla: &str, confirmando: bool) -> bool {
    confirmando && tecla == "Escape"
}

/// Devuelve el foco al botón de la fila cuando la vista ya se pintó.
fn enfocar_boton_luego(fila: NodeRef<html::Div>) {
    set_timeout(
        move || {
            let Some(Some(fila)) = fila.try_get_untracked() else {
                return;
            };
            if let Ok(Some(boton)) = fila.query_selector("button")
                && let Ok(boton) = boton.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = boton.focus();
            }
        },
        Duration::ZERO,
    );
}

/// Mueve el foco a un texto que acaba de aparecer, cuando la vista ya se pintó.
fn enfocar_luego(destino: NodeRef<html::P>) {
    set_timeout(
        move || {
            if let Some(Some(el)) = destino.try_get_untracked() {
                let _ = el.focus();
            }
        },
        Duration::ZERO,
    );
}

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas nativas)
// ---------------------------------------------------------------------------

/// Qué se pide hacer con una regla.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Orden {
    /// Mandarla a la Bandeja del dueño (o aprobarla directo si el dueño es Sofía).
    PedirSi,
    /// Dejarla cerrada: no se comparte.
    Cerrar,
    /// Cambiar el nivel propuesto.
    Nivel(Nivel),
}

/// Reglas de un mismo par de áreas, para mostrarlas juntas.
#[derive(Clone, Debug, PartialEq)]
struct Grupo {
    titulo: String,
    ids: Vec<String>,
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

/// Agrupa por par (de, a) en el orden en que aparece cada par por primera vez.
fn grupos(reglas: &[ReglaCompartir]) -> Vec<Grupo> {
    let pares = reglas
        .iter()
        .map(|r| (r.de, r.a))
        .fold(Vec::new(), |acum, par| {
            if acum.contains(&par) {
                return acum;
            }
            [acum, vec![par]].concat()
        });
    pares
        .into_iter()
        .map(|(de, a)| Grupo {
            titulo: format!("De {} a {}", nombre_area(de), nombre_area(a)),
            ids: reglas
                .iter()
                .filter(|r| r.de == de && r.a == a)
                .map(|r| r.id.clone())
                .collect(),
        })
        .collect()
}

/// Nombre del dueño del dato: por id, si no por primer nombre, si no el id con mayúscula.
pub(super) fn nombre_dueno(personas: &[Persona], dueno_id: &str) -> String {
    let buscado = dueno_id.to_lowercase();
    let por_id = personas.iter().find(|p| p.id.to_lowercase() == buscado);
    let por_nombre = || {
        personas.iter().find(|p| {
            p.nombre.split_whitespace().next().map(str::to_lowercase) == Some(buscado.clone())
        })
    };
    if let Some(p) = por_id.or_else(por_nombre) {
        return p.nombre.clone();
    }
    let mut letras = dueno_id.chars();
    match letras.next() {
        Some(primera) => primera.to_uppercase().chain(letras).collect(),
        None => String::new(),
    }
}

/// Devuelve las reglas con el nivel de una regla cambiado. No toca la entrada.
fn con_nivel(reglas: &[ReglaCompartir], id: &str, nivel: Nivel) -> Vec<ReglaCompartir> {
    reglas
        .iter()
        .map(|r| {
            if r.id == id {
                ReglaCompartir { nivel, ..r.clone() }
            } else {
                r.clone()
            }
        })
        .collect()
}

/// El nivel solo se puede ajustar en lo que Celia no propuso como "nunca" (nómina y salarios
/// se quedan cerrados).
fn nivel_editable(id: &str) -> bool {
    reglas_propuestas()
        .iter()
        .find(|r| r.id == id)
        .is_some_and(|r| r.nivel != Nivel::Nunca)
}

fn texto_nivel(n: Nivel) -> &'static str {
    match n {
        Nivel::Completo => "Lo ve completo",
        Nivel::SoloResumen => "Ve solo un resumen",
        Nivel::Nunca => "No lo ve nunca",
    }
}

fn etiqueta_segmento(n: Nivel) -> &'static str {
    match n {
        Nivel::Completo => "Completo",
        Nivel::SoloResumen => "Solo resumen",
        Nivel::Nunca => "Nunca",
    }
}

fn tono_nivel(n: Nivel) -> Tono {
    match n {
        Nivel::Completo => Tono::Bien,
        Nivel::SoloResumen => Tono::Atencion,
        Nivel::Nunca => Tono::Neutro,
    }
}

/// Cuántas reglas ya tienen respuesta (aprobadas o rechazadas).
fn resueltas(reglas: &[ReglaCompartir]) -> usize {
    reglas
        .iter()
        .filter(|r| r.estado != EstadoRegla::Propuesta)
        .count()
}

/// "Queda 1 regla sin resolver." / "Quedan 3 reglas sin resolver."
fn texto_pendientes(n: usize) -> String {
    if n == 1 {
        return "Queda 1 regla sin resolver. Lo que siga pendiente no se usa.".to_string();
    }
    format!("Quedan {n} reglas sin resolver. Lo que siga pendiente no se usa.")
}

fn porcentaje(hechas: usize, total: usize) -> usize {
    if total == 0 {
        return 0;
    }
    hechas * 100 / total
}

/// Agrega un id sin repetirlo, devolviendo una lista nueva.
fn con_id(ids: &[String], id: &str) -> Vec<String> {
    if ids.iter().any(|i| i == id) {
        return ids.to_vec();
    }
    [ids, &[id.to_string()]].concat()
}

fn sin_id(ids: &[String], id: &str) -> Vec<String> {
    ids.iter().filter(|i| *i != id).cloned().collect()
}

fn aviso_aprobada(dueno: &str, dato: &str, directo: bool) -> String {
    if directo {
        return format!("Aprobaste «{dato}». Amanita lo anotó en el registro.");
    }
    format!("{dueno} dijo que sí a «{dato}». Amanita lo anotó en el registro.")
}

fn aviso_cerrada(dato: &str, a: Area) -> String {
    format!(
        "Quedó cerrado: «{dato}» no se comparte con {}.",
        nombre_area(a)
    )
}

/// "Volver a empezar" solo tiene sentido si ya hay algo resuelto.
fn mostrar_reinicio(hechas: usize) -> bool {
    hechas > 0
}

/// Cada reinicio abre una generación nueva: lo que se pidió antes ya no cuenta.
fn siguiente_generacion(actual: u32) -> u32 {
    actual.wrapping_add(1)
}

/// Una respuesta simulada solo se aplica si sigue en la generación en que se pidió.
fn respuesta_vigente(pedida_en: u32, actual: u32) -> bool {
    pedida_en == actual
}

/// Lo que se hace cuando llega el "sí" simulado del dueño: las reglas con esa ya aprobada, o
/// None si la orden es de una generación anterior (hubo un reinicio) o la regla ya no existe.
fn respuesta_simulada(
    generacion_actual: u32,
    generacion_de_la_orden: u32,
    reglas: &[ReglaCompartir],
    id: &str,
) -> Option<Vec<ReglaCompartir>> {
    if !respuesta_vigente(generacion_de_la_orden, generacion_actual) {
        return None;
    }
    if !reglas.iter().any(|r| r.id == id) {
        return None;
    }
    Some(aprobar(reglas, id))
}

/// El nivel que marca el selector: una regla cerrada no comparte nada, aunque guarde el nivel
/// que Celia había propuesto.
fn nivel_mostrado(r: &ReglaCompartir) -> Nivel {
    if r.estado == EstadoRegla::Rechazada {
        return Nivel::Nunca;
    }
    r.nivel
}

/// La cartera de Finanzas ya está abierta para Ventas (aprobada y con algún nivel distinto de Nunca).
fn cartera_abierta(reglas: &[ReglaCompartir]) -> bool {
    nivel_para(reglas, Area::Finanzas, Area::Ventas, DATO_CARTERA) != Nivel::Nunca
}

/// "Volver a Descuento" se ofrece solo a quien llegó desde ahí y ya dejó la cartera abierta.
fn volver_a_descuento(desde: Option<&str>, reglas: &[ReglaCompartir]) -> bool {
    desde == Some(DESDE_DESCUENTO) && cartera_abierta(reglas)
}

/// El único botón que lleva a /descuento. Quien vino de ahí ve "Volver a Descuento"; el resto, en
/// cuanto la cartera queda abierta, ve "Ver el descuento de Café Altura". Nunca los dos.
fn boton_descuento(desde: Option<&str>, reglas: &[ReglaCompartir]) -> Option<&'static str> {
    if volver_a_descuento(desde, reglas) {
        return Some(TEXTO_VOLVER_A_DESCUENTO);
    }
    cartera_abierta(reglas).then_some(TEXTO_VER_DESCUENTO)
}

/// El aviso de arriba (con el botón a Descuento) solo importa al aprobar la cartera: con las demás
/// reglas la vista se queda donde está y el estado dentro de la tarjeta basta.
fn debe_desplazar_al_aviso(regla_id: &str) -> bool {
    regla_id == ID_REGLA_CARTERA
}

/// Id de la primera regla de la primera tarjeta: a donde lleva "Empezar por ...".
fn primera_regla_id(grupos: &[Grupo]) -> Option<&str> {
    grupos
        .iter()
        .find_map(|g| g.ids.first())
        .map(String::as_str)
}

/// "Empezar por Cartera por cliente" solo mientras no hay ninguna regla resuelta.
fn mostrar_empezar(hechas: usize) -> bool {
    hechas == 0
}

/// "Ver mi primer día" es primario en "Tu avance" cuando ya hay una regla resuelta y no hay otro
/// primario (el botón a Descuento). Antes de eso, o con Descuento a la vista, es secundario.
fn variante_primer_dia(hechas: usize, hay_boton_descuento: bool) -> Variante {
    if hechas > 0 && !hay_boton_descuento {
        return Variante::Primario;
    }
    Variante::Secundario
}

/// Id del elemento de una regla, para llevar la vista hasta ella.
fn ancla_de_regla(id: &str) -> String {
    format!("regla-{id}")
}

fn clave_auditoria(l: &Auditoria) -> String {
    format!("{}|{}|{}|{}", l.honguito, l.que_hizo, l.permiso, l.cuando)
}

// ---------------------------------------------------------------------------
// Pantalla
// ---------------------------------------------------------------------------

#[component]
pub fn Permisos() -> impl IntoView {
    let estado = EstadoApp::usar();
    let navegar = use_navigate();
    let en_bandeja = RwSignal::new(Vec::<String>::new());
    let aviso = RwSignal::new(String::new());
    // Sube con cada reinicio: las respuestas simuladas pendientes se descartan al llegar.
    let generacion = RwSignal::new(0u32);
    let confirmando = RwSignal::new(false);
    let pregunta_reinicio = NodeRef::<html::P>::new();
    let aviso_ref = NodeRef::<html::P>::new();
    let bloque_aviso = NodeRef::<html::Div>::new();
    let fila_reinicio = NodeRef::<html::Div>::new();
    let personas = estado.corpus.with_value(|c| c.personas.clone());
    let por_grupo = estado.reglas.with_untracked(|r| grupos(r));
    let primera_regla = primera_regla_id(&por_grupo).map(str::to_string);

    let aplicar = {
        let personas = personas.clone();
        Callback::new(move |(id, orden): (String, Orden)| {
            let Some(regla) = estado
                .reglas
                .with_untracked(|r| r.iter().find(|x| x.id == id).cloned())
            else {
                return;
            };
            let dueno = nombre_dueno(&personas, &regla.dueno_id);
            match orden {
                Orden::Nivel(n) => estado.reglas.update(|r| *r = con_nivel(r, &id, n)),
                Orden::Cerrar => {
                    estado.reglas.update(|r| *r = rechazar(r, &id));
                    aviso.set(aviso_cerrada(&regla.dato, regla.a));
                }
                Orden::PedirSi if regla.dueno_id == ID_SOFIA => {
                    estado.reglas.update(|r| *r = aprobar(r, &id));
                    aviso.set(aviso_aprobada(&dueno, &regla.dato, true));
                }
                Orden::PedirSi => {
                    en_bandeja.update(|v| *v = con_id(v, &id));
                    aviso.set(format!("Mandado a la Bandeja de {dueno}."));
                    let pedida_en = generacion.get_untracked();
                    let al_aviso = debe_desplazar_al_aviso(&id);
                    set_timeout(
                        move || {
                            let nuevas = generacion.try_get_untracked().and_then(|actual| {
                                estado
                                    .reglas
                                    .try_with_untracked(|r| {
                                        respuesta_simulada(actual, pedida_en, r, &id)
                                    })
                                    .flatten()
                            });
                            let Some(nuevas) = nuevas else {
                                return;
                            };
                            let _ = estado.reglas.try_set(nuevas);
                            let _ = en_bandeja.try_update(|v| *v = sin_id(v, &id));
                            let _ = aviso.try_set(aviso_aprobada(&dueno, &regla.dato, false));
                            // El aviso y el botón a Descuento están arriba: se lleva la vista a ellos
                            // cuando ya se pintaron.
                            if !al_aviso {
                                return;
                            }
                            set_timeout(
                                move || {
                                    if let Some(Some(el)) = bloque_aviso.try_get_untracked() {
                                        desplazar_a(&el);
                                    }
                                },
                                Duration::ZERO,
                            );
                        },
                        Duration::from_millis(ESPERA_BANDEJA_MS),
                    );
                }
            }
        })
    };

    let hechas = Memo::new(move |_| estado.reglas.with(|r| resueltas(r)));
    let total = estado.reglas.with_untracked(Vec::len);
    let pendientes = move || total.saturating_sub(hechas.get());
    let registro = Memo::new(move |_| estado.reglas.with(|r| registro_auditoria(r)));
    let navegar_descuento = navegar.clone();
    let al_siguiente = Callback::new(move |_| navegar(RUTA_SIGUIENTE, Default::default()));
    let al_descuento =
        Callback::new(move |_| navegar_descuento(RUTA_DESCUENTO, Default::default()));
    // Con la cartera abierta hay un solo botón a /descuento: "Volver a Descuento" si se llegó de
    // ahí, "Ver el descuento de Café Altura" si no.
    let consulta = use_query_map();
    let texto_descuento = Memo::new(move |_| {
        let desde = consulta.read().get("desde");
        estado.reglas.with(|r| boton_descuento(desde.as_deref(), r))
    });
    let pedir_confirmacion = Callback::new(move |_| {
        confirmando.set(true);
        enfocar_luego(pregunta_reinicio);
    });
    let cancelar_reinicio = Callback::new(move |_| {
        confirmando.set(false);
        aviso.set(AVISO_REINICIO_CANCELADO.to_string());
        enfocar_luego(aviso_ref);
    });
    // Escape se escucha en la ventana mientras se confirma: el foco puede estar en cualquier parte.
    let escucha = StoredValue::new_local(None::<WindowListenerHandle>);
    let quitar_escucha = move || {
        if let Some(handle) = escucha.try_update_value(|h| h.take()).flatten() {
            handle.remove();
        }
    };
    Effect::new(move |_| {
        quitar_escucha();
        if !confirmando.get() {
            return;
        }
        let handle = window_event_listener(leptos::ev::keydown, move |e| {
            if cierra_la_confirmacion(&e.key(), confirmando.get_untracked()) {
                e.prevent_default();
                confirmando.set(false);
                aviso.set(AVISO_REINICIO_CANCELADO.to_string());
                enfocar_boton_luego(fila_reinicio);
            }
        });
        escucha.set_value(Some(handle));
    });
    on_cleanup(quitar_escucha);
    // Reinicia las reglas de permisos y las acciones aprobadas o descartadas (se tomaron con un
    // permiso que ya no existe). La entrevista y las fuentes se quedan: el reinicio total vive en
    // la bienvenida, con `EstadoApp::reiniciar_sesion`. Este cambio se guarda solo, porque
    // `activar_persistencia` sigue la sesion completa.
    let reiniciar = Callback::new(move |_| {
        generacion.update(|g| *g = siguiente_generacion(*g));
        estado.reiniciar_permisos();
        en_bandeja.set(Vec::new());
        confirmando.set(false);
        aviso.set(AVISO_REINICIO.to_string());
        enfocar_luego(aviso_ref);
    });
    let al_empezar = Callback::new(move |_| {
        if let Some(id) = primera_regla.as_deref() {
            ir_a_regla(id);
        }
    });

    let tarjetas = por_grupo
        .into_iter()
        .map(|g| {
            let filas = g
                .ids
                .iter()
                .map(|id| {
                    let dueno = estado.reglas.with_untracked(|r| {
                        r.iter()
                            .find(|x| &x.id == id)
                            .map(|x| nombre_dueno(&personas, &x.dueno_id))
                            .unwrap_or_default()
                    });
                    view! { <FilaRegla id=id.clone() dueno=dueno en_bandeja=en_bandeja aplicar=aplicar /> }
                })
                .collect_view();
            view! {
                <Tarjeta titulo=g.titulo.clone()>
                    <div class="pila">{filas}</div>
                </Tarjeta>
            }
        })
        .collect_view();

    view! {
        <AppShell>
            <Encabezado
                etiqueta="Permisos".to_string()
                titulo="Qué comparte cada área".to_string()
                bajada="Celia propuso seis reglas. Tú ajustas el nivel, el dueño de cada dato dice sí y Amanita deja todo escrito."
                    .to_string()
            />
            <Tarjeta titulo="Tu avance".to_string()>
                <div class="pila">
                    <div
                        class="progreso"
                        role="progressbar"
                        aria-label="Reglas resueltas"
                        aria-valuemin="0"
                        aria-valuemax=total
                        aria-valuenow=move || hechas.get()
                    >
                        <span style=move || format!("width: {}%", porcentaje(hechas.get(), total))></span>
                    </div>
                    <p class="texto-2">
                        {move || format!("{} de {} reglas resueltas.", hechas.get(), total)}
                    </p>
                    <div class="pila ancla-resultado" id=ID_ANCLA_AVISO node_ref=bloque_aviso>
                        <p
                            class="texto"
                            role="status"
                            aria-live="polite"
                            tabindex="-1"
                            style=SIN_ARO
                            node_ref=aviso_ref
                        >
                            {move || aviso.get()}
                        </p>
                        {move || {
                            texto_descuento
                                .get()
                                .map(|texto| {
                                    view! {
                                        <div>
                                            <Boton
                                                texto=texto.to_string()
                                                variante=Variante::Primario
                                                al_hacer_clic=al_descuento
                                            />
                                        </div>
                                    }
                                })
                        }}
                    </div>
                    {move || {
                        mostrar_empezar(hechas.get())
                            .then(|| {
                                view! {
                                    <div>
                                        <Boton
                                            texto=TEXTO_EMPEZAR.to_string()
                                            variante=Variante::Primario
                                            al_hacer_clic=al_empezar
                                        />
                                    </div>
                                }
                            })
                    }}
                    {move || {
                        if !mostrar_reinicio(hechas.get()) {
                            return None;
                        }
                        let vista = if confirmando.get() {
                            view! {
                                <div class="pila" role="group" aria-label="Confirmar reinicio">
                                    <p class="texto" tabindex="-1" style=SIN_ARO node_ref=pregunta_reinicio>
                                        {TEXTO_CONFIRMAR_REINICIO}
                                    </p>
                                    <div class="fila-h">
                                        <Boton
                                            texto="Sí, reiniciar".to_string()
                                            variante=Variante::Secundario
                                            al_hacer_clic=reiniciar
                                        />
                                        <Boton
                                            texto="Cancelar".to_string()
                                            variante=Variante::Fantasma
                                            al_hacer_clic=cancelar_reinicio
                                        />
                                    </div>
                                </div>
                            }
                            .into_any()
                        } else {
                            view! {
                                <div node_ref=fila_reinicio>
                                    <Boton
                                        texto="Volver a empezar".to_string()
                                        variante=Variante::Fantasma
                                        al_hacer_clic=pedir_confirmacion
                                    />
                                </div>
                            }
                            .into_any()
                        };
                        Some(vista)
                    }}
                    {move || {
                        let variante = variante_primer_dia(
                            hechas.get(),
                            texto_descuento.get().is_some(),
                        );
                        view! {
                            <div>
                                <Boton
                                    texto="Ver mi primer día".to_string()
                                    variante=variante
                                    al_hacer_clic=al_siguiente
                                />
                            </div>
                        }
                    }}
                </div>
            </Tarjeta>
            <div class="dos-columnas">
                <div class="pila">{tarjetas}</div>
                <Tarjeta titulo="Lo que hizo cada honguito".to_string()>
                    <p class="texto-2">
                        "Amanita revisa cada lectura y la deja escrita aquí. Cambia cuando apruebas o cierras una regla."
                    </p>
                    <div role="list" aria-label="Registro de Amanita">
                        <For
                            each=move || registro.get()
                            key=clave_auditoria
                            children=|l| {
                                view! {
                                    <div class="fila subir" role="listitem">
                                        <Avatar nombre=l.honguito.clone() agente=true tamano=TamanoAvatar::Pequeno />
                                        <div class="fila-cuerpo">
                                            <span class="fila-titulo">{format!("{} {}", l.honguito, l.que_hizo)}</span>
                                            <span class="fila-sub">{format!("{} · {}", l.permiso, l.cuando)}</span>
                                        </div>
                                    </div>
                                }
                            }
                        />
                    </div>
                </Tarjeta>
            </div>
            <Tarjeta>
                <div class="pila">
                    <h2 class="titulo-m">"Listo para tu primer día"</h2>
                    <p class="texto-2">
                        "Con estos permisos, Celia te muestra lo que tu equipo ya sabe. Puedes volver aquí cuando quieras."
                    </p>
                    {move || {
                        let n = pendientes();
                        (n != 0).then(|| view! { <Estado texto=texto_pendientes(n) tono=Tono::Atencion /> })
                    }}
                    <div>
                        <Boton
                            texto="Ver mi primer día".to_string()
                            variante=Variante::Primario
                            al_hacer_clic=al_siguiente
                        />
                    </div>
                </div>
            </Tarjeta>
        </AppShell>
    }
}

/// Botón de una regla: igual que Boton, pero con un nombre accesible que dice de qué dato habla.
#[component]
fn BotonRegla(
    texto: String,
    aria: String,
    variante: Variante,
    al_hacer_clic: Callback<()>,
) -> impl IntoView {
    let clase = match variante {
        Variante::Primario => "boton boton-primario",
        Variante::Secundario => "boton boton-secundario",
        Variante::Fantasma => "boton boton-fantasma",
    };
    view! {
        <button type="button" class=clase aria-label=aria on:click=move |_| al_hacer_clic.run(())>
            {texto}
        </button>
    }
}

/// Una regla: dato, por qué, nivel, estado y lo que se puede hacer ahora.
#[component]
fn FilaRegla(
    id: String,
    dueno: String,
    en_bandeja: RwSignal<Vec<String>>,
    aplicar: Callback<(String, Orden)>,
) -> impl IntoView {
    let estado = EstadoApp::usar();
    let regla = {
        let id = id.clone();
        Memo::new(move |_| {
            estado
                .reglas
                .with(|r| r.iter().find(|x| x.id == id).cloned())
        })
    };
    let Some(inicial) = regla.get_untracked() else {
        return ().into_any();
    };
    let linea = NodeRef::<html::P>::new();
    let enfocar_linea = move || {
        if let Some(el) = linea.get_untracked() {
            let _ = el.focus();
        }
    };
    let ordenar = {
        let id = id.clone();
        move |orden: Orden| {
            aplicar.run((id.clone(), orden));
            enfocar_linea();
        }
    };
    let esta_en_bandeja = {
        let id = id.clone();
        Memo::new(move |_| en_bandeja.with(|v| v.contains(&id)))
    };
    let sofia_decide = inicial.dueno_id == ID_SOFIA;
    let ancla = ancla_de_regla(&id);
    let dato = inicial.dato.clone();
    let area_a = nombre_area(inicial.a);

    let segmentos = if nivel_editable(&id) {
        let botones = [Nivel::Completo, Nivel::SoloResumen, Nivel::Nunca]
            .into_iter()
            .map(|n| {
                let dato = dato.clone();
                view! {
                    <button
                        type="button"
                        style="min-height: 44px"
                        aria-label=format!("{}: {}", dato, etiqueta_segmento(n))
                        aria-pressed=move || {
                            regla
                                .get()
                                .is_some_and(|r| nivel_mostrado(&r) == n)
                                .to_string()
                        }
                        disabled=move || {
                            regla.get().is_none_or(|r| r.estado != EstadoRegla::Propuesta)
                                || esta_en_bandeja.get()
                        }
                        on:click={
                            let ordenar = ordenar.clone();
                            move |_| ordenar(Orden::Nivel(n))
                        }
                    >
                        {etiqueta_segmento(n)}
                    </button>
                }
            })
            .collect_view();
        view! {
            <div class="pila">
                <span class="texto-3">{format!("Cuánto vería {area_a}")}</span>
                <div class="segmentos" role="group" aria-label=format!("Nivel para {}", dato)>
                    {botones}
                </div>
            </div>
        }
        .into_any()
    } else {
        view! { <Estado texto=texto_nivel(Nivel::Nunca).to_string() tono=Tono::Neutro /> }
            .into_any()
    };

    let linea_estado = {
        let dueno = dueno.clone();
        move || {
            let r = regla.get()?;
            if esta_en_bandeja.get() {
                return Some(
                    view! { <Pensando texto=format!("{dueno} está mirando la propuesta") mudo=true /> }
                        .into_any(),
                );
            }
            let (texto, tono) = match r.estado {
                EstadoRegla::Propuesta => (
                    format!(
                        "Propuesta de Celia, falta el sí de {}",
                        if sofia_decide { "Sofía" } else { &dueno }
                    ),
                    Tono::Neutro,
                ),
                EstadoRegla::Aprobada => (
                    format!(
                        "{} por {}",
                        "Aprobada",
                        if sofia_decide { "ti" } else { &dueno }
                    ),
                    Tono::Bien,
                ),
                EstadoRegla::Rechazada => ("Cerrada: no se comparte".to_string(), Tono::Atencion),
            };
            Some(view! { <Estado texto=texto tono=tono /> }.into_any())
        }
    };

    let acciones = {
        let dueno = dueno.clone();
        let dato = dato.clone();
        let ordenar = ordenar.clone();
        move || {
            let r = regla.get()?;
            if esta_en_bandeja.get() {
                return None;
            }
            let pedir_texto = if sofia_decide {
                "Aprobar".to_string()
            } else {
                format!("Mandar a la Bandeja de {dueno}")
            };
            let pedir = {
                let ordenar = ordenar.clone();
                Callback::new(move |_| ordenar(Orden::PedirSi))
            };
            let cerrar = {
                let ordenar = ordenar.clone();
                Callback::new(move |_| ordenar(Orden::Cerrar))
            };
            let vista = match r.estado {
                EstadoRegla::Propuesta => view! {
                    <BotonRegla
                        texto=pedir_texto.clone()
                        aria=format!("{pedir_texto}: {dato}")
                        variante=Variante::Secundario
                        al_hacer_clic=pedir
                    />
                    <BotonRegla
                        texto="Mejor no compartir".to_string()
                        aria=format!("Mejor no compartir: {dato}")
                        variante=Variante::Fantasma
                        al_hacer_clic=cerrar
                    />
                }
                .into_any(),
                EstadoRegla::Aprobada => view! {
                    <BotonRegla
                        texto="Dejar de compartir".to_string()
                        aria=format!("Dejar de compartir: {dato}")
                        variante=Variante::Fantasma
                        al_hacer_clic=cerrar
                    />
                }
                .into_any(),
                EstadoRegla::Rechazada => view! {
                    <BotonRegla
                        texto="Volver a pedirlo".to_string()
                        aria=format!("Volver a pedirlo: {dato}")
                        variante=Variante::Secundario
                        al_hacer_clic=pedir
                    />
                }
                .into_any(),
            };
            Some(vista)
        }
    };

    view! {
        <div class="tarjeta-plana pila ancla-resultado" id=ancla tabindex="-1" style=SIN_ARO>
            <div class="fila-cuerpo">
                <h3 class="titulo-s">{inicial.dato.clone()}</h3>
                <p class="texto-2">{inicial.por_que.clone()}</p>
            </div>
            {segmentos}
            <p class="texto" tabindex="-1" node_ref=linea>{linea_estado}</p>
            <div class="fila-h">{acciones}</div>
            <p class="texto-3">{format!("Decide {dueno}. Revisa {}.", inicial.revisa)}</p>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use memoria::corpus::andina;
    use web_sys::ScrollBehavior;

    #[test]
    fn al_mandar_la_cartera_solo_el_aviso_es_region_de_estado() {
        let fuente = include_str!("permisos.rs");
        let codigo = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        // El aviso de arriba es la única región de estado de la pantalla.
        assert_eq!(codigo.matches("role=\"status\"").count(), 1);
        // La fila "está mirando la propuesta" se ve, pero no se anuncia dos veces.
        let usos: Vec<&str> = codigo
            .match_indices("<Pensando")
            .map(|(i, _)| &codigo[i..])
            .collect();
        assert!(!usos.is_empty());
        for uso in usos {
            let etiqueta = uso.split("/>").next().unwrap_or_default();
            assert!(
                etiqueta.contains("mudo=true"),
                "Pensando sin mudo: {etiqueta}"
            );
        }
    }

    fn id_de(reglas: &[ReglaCompartir], dato: &str) -> String {
        reglas
            .iter()
            .find(|r| r.dato.contains(dato))
            .expect("regla")
            .id
            .clone()
    }

    #[test]
    fn agrupa_las_seis_reglas_en_tres_pares_de_areas() {
        let g = grupos(&reglas_propuestas());
        let titulos: Vec<&str> = g.iter().map(|x| x.titulo.as_str()).collect();
        assert_eq!(
            titulos,
            [
                "De Finanzas a Ventas",
                "De Ventas a Marketing",
                "De Personas a Ventas"
            ]
        );
        assert_eq!(
            g[0].ids,
            [
                "fin-ventas-cartera",
                "fin-ventas-margenes",
                "fin-ventas-nomina"
            ]
        );
        assert_eq!(g.iter().map(|x| x.ids.len()).sum::<usize>(), 6);
        assert!(grupos(&[]).is_empty());
    }

    #[test]
    fn el_dueno_sale_del_corpus_y_cae_a_un_nombre_legible() {
        let personas = andina().personas;
        assert_eq!(nombre_dueno(&personas, "martin"), "Martín");
        assert_eq!(nombre_dueno(&personas, "sofia"), "Sofía");
        assert_eq!(nombre_dueno(&personas, "laura"), "Laura");
        assert_eq!(nombre_dueno(&personas, "pedro"), "Pedro");
        assert_eq!(nombre_dueno(&[], ""), "");
    }

    #[test]
    fn cambiar_el_nivel_no_muta_y_toca_solo_esa_regla() {
        let reglas = reglas_propuestas();
        let copia = reglas.clone();
        let id = id_de(&reglas, "Cartera");
        let nuevas = con_nivel(&reglas, &id, Nivel::SoloResumen);
        assert_eq!(reglas, copia);
        assert_eq!(
            nuevas.iter().find(|r| r.id == id).map(|r| r.nivel),
            Some(Nivel::SoloResumen)
        );
        let iguales = nuevas
            .iter()
            .zip(&reglas)
            .filter(|(n, _)| n.id != id)
            .all(|(n, o)| n == o);
        assert!(iguales);
        assert_eq!(con_nivel(&reglas, "no-existe", Nivel::Nunca), reglas);
    }

    #[test]
    fn solo_se_ajusta_el_nivel_de_lo_que_no_nace_cerrado() {
        assert!(nivel_editable("fin-ventas-cartera"));
        assert!(nivel_editable("per-ventas-manual"));
        assert!(!nivel_editable("fin-ventas-nomina"));
        assert!(!nivel_editable("per-ventas-salarios"));
        assert!(!nivel_editable("no-existe"));
    }

    #[test]
    fn textos_de_nivel_en_espanol_natural_y_sin_rayas_largas() {
        for n in [Nivel::Completo, Nivel::SoloResumen, Nivel::Nunca] {
            for t in [texto_nivel(n), etiqueta_segmento(n)] {
                assert!(!t.is_empty() && !t.contains('\u{2014}'));
            }
        }
        assert_eq!(tono_nivel(Nivel::Completo), Tono::Bien);
        assert_eq!(tono_nivel(Nivel::SoloResumen), Tono::Atencion);
        assert_eq!(tono_nivel(Nivel::Nunca), Tono::Neutro);
    }

    #[test]
    fn cuenta_las_reglas_resueltas_y_el_porcentaje() {
        let reglas = reglas_propuestas();
        assert_eq!(resueltas(&reglas), 0);
        let dos = rechazar(&aprobar(&reglas, "fin-ventas-cartera"), "fin-ventas-nomina");
        assert_eq!(resueltas(&dos), 2);
        assert_eq!(porcentaje(2, 6), 33);
        assert_eq!(porcentaje(6, 6), 100);
        assert_eq!(porcentaje(0, 0), 0);
    }

    #[test]
    fn los_pendientes_se_dicen_en_singular_y_plural() {
        assert!(texto_pendientes(1).starts_with("Queda 1 regla sin resolver."));
        assert!(texto_pendientes(4).starts_with("Quedan 4 reglas sin resolver."));
    }

    #[test]
    fn la_bandeja_no_repite_ids_ni_muta() {
        let uno = con_id(&[], "a");
        let dos = con_id(&uno, "a");
        assert_eq!(dos, ["a"]);
        let tres = con_id(&dos, "b");
        assert_eq!(tres, ["a", "b"]);
        assert_eq!(uno, ["a"]);
        assert_eq!(sin_id(&tres, "a"), ["b"]);
    }

    #[test]
    fn avisos_dicen_quien_dio_el_si() {
        assert_eq!(
            aviso_aprobada("Martín", "Cartera por cliente", false),
            "Martín dijo que sí a «Cartera por cliente». Amanita lo anotó en el registro."
        );
        assert!(aviso_aprobada("Sofía", "Clientes y segmentos", true).starts_with("Aprobaste"));
        assert_eq!(
            aviso_cerrada("Nómina", Area::Ventas),
            "Quedó cerrado: «Nómina» no se comparte con Ventas."
        );
    }

    #[test]
    fn el_reinicio_solo_se_ofrece_si_hay_avance() {
        assert!(!mostrar_reinicio(0));
        assert!(mostrar_reinicio(1));
        assert!(mostrar_reinicio(6));
    }

    #[test]
    fn una_respuesta_pendiente_no_sobrevive_a_un_reinicio() {
        let al_pedir = 3;
        assert!(respuesta_vigente(al_pedir, al_pedir), "sin reinicio llega");
        let despues = siguiente_generacion(al_pedir);
        assert_ne!(despues, al_pedir);
        assert!(
            !respuesta_vigente(al_pedir, despues),
            "con reinicio se descarta"
        );
        assert!(
            respuesta_vigente(despues, despues),
            "lo pedido despues sí llega"
        );
        assert_ne!(siguiente_generacion(u32::MAX), u32::MAX);
    }

    #[test]
    fn la_respuesta_simulada_aprueba_solo_si_sigue_la_generacion() {
        let mut reglas = reglas_propuestas();
        reglas = con_nivel(&reglas, "fin-ventas-cartera", Nivel::SoloResumen);
        let copia = reglas.clone();
        let nuevas = respuesta_simulada(2, 2, &reglas, "fin-ventas-cartera").expect("vigente");
        assert_eq!(reglas, copia, "no muta la entrada");
        let aprobada = nuevas
            .iter()
            .find(|r| r.id == "fin-ventas-cartera")
            .expect("regla");
        assert_eq!(aprobada.estado, EstadoRegla::Aprobada);
        assert_eq!(
            aprobada.nivel,
            Nivel::SoloResumen,
            "conserva el nivel que eligió Sofía"
        );
        assert_eq!(resueltas(&nuevas), 1);
        // Tras un reinicio la respuesta pedida antes ya no cuenta.
        assert_eq!(
            respuesta_simulada(3, 2, &reglas, "fin-ventas-cartera"),
            None
        );
        assert_eq!(
            respuesta_simulada(0, u32::MAX, &reglas, "fin-ventas-cartera"),
            None
        );
        // Y una regla que ya no existe no inventa nada.
        assert_eq!(respuesta_simulada(2, 2, &reglas, "no-existe"), None);
        assert_eq!(respuesta_simulada(2, 2, &[], "fin-ventas-cartera"), None);
    }

    #[test]
    fn una_regla_cerrada_se_muestra_en_nunca_y_el_resto_en_su_nivel() {
        let reglas = reglas_propuestas();
        let cartera = reglas
            .iter()
            .find(|r| r.id == "fin-ventas-cartera")
            .expect("regla");
        assert_eq!(cartera.nivel, Nivel::Completo);
        assert_eq!(nivel_mostrado(cartera), Nivel::Completo, "propuesta");
        let cerrada = rechazar(&reglas, "fin-ventas-cartera");
        let r = cerrada
            .iter()
            .find(|r| r.id == "fin-ventas-cartera")
            .expect("regla");
        assert_eq!(r.nivel, Nivel::Completo, "el nivel guardado no cambia");
        assert_eq!(nivel_mostrado(r), Nivel::Nunca, "cerrada se ve como Nunca");
        let aprobada = aprobar(&reglas, "fin-ventas-cartera");
        let r = aprobada
            .iter()
            .find(|r| r.id == "fin-ventas-cartera")
            .expect("regla");
        assert_eq!(nivel_mostrado(r), Nivel::Completo);
    }

    #[test]
    fn volver_a_descuento_solo_si_se_vino_de_ahi_y_la_cartera_quedo_aprobada() {
        let aprobada = |n| {
            con_nivel(
                &aprobar(&reglas_propuestas(), "fin-ventas-cartera"),
                "fin-ventas-cartera",
                n,
            )
        };
        assert!(volver_a_descuento(
            Some("descuento"),
            &aprobada(Nivel::Completo)
        ));
        assert!(volver_a_descuento(
            Some("descuento"),
            &aprobada(Nivel::SoloResumen)
        ));
        assert!(
            !volver_a_descuento(Some("descuento"), &aprobada(Nivel::Nunca)),
            "aprobada en Nunca no sirve"
        );
        assert!(
            !volver_a_descuento(Some("descuento"), &reglas_propuestas()),
            "sin aprobar"
        );
        let cerrada = rechazar(&reglas_propuestas(), "fin-ventas-cartera");
        assert!(!volver_a_descuento(Some("descuento"), &cerrada));
        assert!(!volver_a_descuento(None, &aprobada(Nivel::Completo)));
        assert!(!volver_a_descuento(
            Some("otra"),
            &aprobada(Nivel::Completo)
        ));
        assert!(!volver_a_descuento(Some(""), &aprobada(Nivel::Completo)));
    }

    #[test]
    fn el_boton_de_descuento_sale_al_aprobar_la_cartera_y_es_uno_solo() {
        let sin_aprobar = reglas_propuestas();
        let aprobada = aprobar(&sin_aprobar, "fin-ventas-cartera");
        assert_eq!(boton_descuento(None, &sin_aprobar), None, "sin aprobar");
        assert_eq!(
            boton_descuento(Some("descuento"), &sin_aprobar),
            None,
            "con ?desde pero sin aprobar"
        );
        assert_eq!(
            boton_descuento(None, &aprobada),
            Some("Ver el descuento de Café Altura"),
            "aprobada, sin ?desde"
        );
        assert_eq!(
            boton_descuento(Some("otra"), &aprobada),
            Some("Ver el descuento de Café Altura")
        );
        assert_eq!(
            boton_descuento(Some("descuento"), &aprobada),
            Some("Volver a Descuento"),
            "con ?desde=descuento solo el de siempre, sin duplicar"
        );
        let cerrada = rechazar(&sin_aprobar, "fin-ventas-cartera");
        assert_eq!(boton_descuento(None, &cerrada), None, "cerrada");
        let en_nunca = con_nivel(&aprobada, "fin-ventas-cartera", Nivel::Nunca);
        assert_eq!(boton_descuento(None, &en_nunca), None, "aprobada en Nunca");
    }

    #[test]
    fn los_textos_del_boton_de_descuento_no_llevan_raya_larga() {
        for t in [TEXTO_VER_DESCUENTO, TEXTO_VOLVER_A_DESCUENTO] {
            assert!(!t.contains('\u{2014}'), "{t}");
        }
    }

    #[test]
    fn el_registro_cambia_al_aprobar_y_la_clave_es_estable() {
        let reglas = reglas_propuestas();
        let antes = registro_auditoria(&reglas);
        let despues = registro_auditoria(&aprobar(&reglas, "fin-ventas-cartera"));
        let claves: Vec<String> = despues.iter().map(clave_auditoria).collect();
        assert!(despues.len() > antes.len());
        assert!(antes.iter().all(|l| claves.contains(&clave_auditoria(l))));
        let mut unicas = claves.clone();
        unicas.sort();
        unicas.dedup();
        assert_eq!(unicas.len(), claves.len());
    }

    #[test]
    fn solo_la_regla_de_cartera_lleva_la_vista_al_aviso() {
        assert!(debe_desplazar_al_aviso("fin-ventas-cartera"));
        assert!(!debe_desplazar_al_aviso("fin-ventas-nomina"));
        assert!(!debe_desplazar_al_aviso("rrhh-manual"));
        assert!(!debe_desplazar_al_aviso(""));
    }

    #[test]
    fn la_regla_de_cartera_es_la_primera_y_el_boton_de_empezar_la_nombra() {
        let reglas = reglas_propuestas();
        let g = grupos(&reglas);
        let primera = primera_regla_id(&g).expect("hay reglas");
        assert_eq!(primera, ID_REGLA_CARTERA);
        let dato = &reglas.iter().find(|r| r.id == primera).expect("regla").dato;
        assert_eq!(dato, "Cartera por cliente");
        assert_eq!(TEXTO_EMPEZAR, format!("Empezar por {dato}"));
        assert_eq!(primera_regla_id(&[]), None);
        assert_eq!(
            primera_regla_id(&[Grupo {
                titulo: "vacío".to_string(),
                ids: Vec::new()
            }]),
            None
        );
    }

    #[test]
    fn con_cero_reglas_resueltas_el_primario_es_empezar_y_ver_mi_primer_dia_es_secundario() {
        assert!(mostrar_empezar(0));
        assert!(!mostrar_empezar(1));
        assert_eq!(variante_primer_dia(0, false), Variante::Secundario);
        assert_eq!(variante_primer_dia(1, false), Variante::Primario);
        assert_eq!(variante_primer_dia(6, false), Variante::Primario);
        assert_eq!(
            variante_primer_dia(1, true),
            Variante::Secundario,
            "si ya hay botón a Descuento, ese es el primario"
        );
    }

    #[test]
    fn el_ancla_de_cada_regla_se_arma_con_su_id() {
        assert_eq!(
            ancla_de_regla("fin-ventas-cartera"),
            "regla-fin-ventas-cartera"
        );
    }

    #[test]
    fn el_desplazamiento_al_aviso_es_suave_salvo_con_movimiento_reducido() {
        assert_eq!(comportamiento_scroll(false), ScrollBehavior::Smooth);
        assert_eq!(comportamiento_scroll(true), ScrollBehavior::Auto);
    }

    #[test]
    fn solo_escape_cierra_la_confirmacion_y_solo_si_esta_abierta() {
        assert!(cierra_la_confirmacion("Escape", true));
        assert!(!cierra_la_confirmacion("Escape", false));
        assert!(!cierra_la_confirmacion("Enter", true));
        assert!(!cierra_la_confirmacion("a", true));
    }

    #[test]
    fn escape_se_escucha_en_la_ventana_el_oyente_se_quita_y_el_foco_vuelve_al_boton() {
        let fuente = include_str!("permisos.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        assert!(sin_pruebas.contains("window_event_listener(leptos::ev::keydown"));
        assert!(sin_pruebas.contains(".remove()"));
        assert!(sin_pruebas.contains("on_cleanup(quitar_escucha)"));
        assert!(sin_pruebas.contains("enfocar_boton_luego(fila_reinicio)"));
        assert!(sin_pruebas.contains("node_ref=fila_reinicio"));
    }

    #[test]
    fn el_texto_de_reinicio_dice_en_simple_que_tambien_se_borran_las_acciones() {
        assert!(TEXTO_CONFIRMAR_REINICIO.contains("acciones"));
        assert!(TEXTO_CONFIRMAR_REINICIO.contains("seis reglas"));
        assert!(TEXTO_CONFIRMAR_REINICIO.contains("entrevista"));
        assert!(AVISO_REINICIO.contains("acciones"));
        for t in [
            TEXTO_CONFIRMAR_REINICIO,
            AVISO_REINICIO,
            TEXTO_EMPEZAR,
            ID_ANCLA_AVISO,
        ] {
            assert!(!t.contains('\u{2014}'), "{t}");
        }
    }
}
