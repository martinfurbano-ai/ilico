//! Caso de uso 3 (W5): /descuento, decidir si se le da el descuento que pide un cliente.
//!
//! Cruza la cartera (solo lo que Finanzas comparte con Ventas), la decisión del comité, la lista
//! de precios y el último mensaje del cliente. Muestra la recomendación con sus razones y pide
//! el sí de Martín (finanzas) por la Bandeja. Si la cartera no está compartida, la pantalla lo
//! dice y no muestra ningún monto. Todo color sale de las clases de main.css.

use std::time::Duration;

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use memoria::fecha::{Fecha, HOY};
use memoria::model::{
    Accion, Area, Cita, Cliente, Decision, DecisionDescuento, Documento, EstadoRegla, Factura,
    Fuente, Nivel, ReglaCompartir, TipoAccion, Tono,
};
use memoria::motor::evaluar_descuento;
use memoria::permisos::{aprobar, nivel_para};
use wasm_bindgen::JsCast;

use super::enfriandose::{
    AccionRevisable, Revision, canal_texto, clase_tono, con_id, dias_texto, legible, pct_texto,
    pesos, revision_de, sin_correo, sin_id, usar_listo,
};
use super::visita::Puntos;
use crate::components::{
    AppShell, ChipFuente, DeDondeSalio, Encabezado, Estado, Fila, Pensando, Tarjeta,
    TextoConCodigos,
};
use crate::estado::{ESPERA_BANDEJA_MS, EstadoApp};

/// El caso del demo: Café Altura pide 8 %.
const NOMBRE_CLIENTE: &str = "Altura";
const PEDIDO_PCT: u8 = 8;
const DATO_CARTERA: &str = "cartera";
const DIAS_POR_VENCER: i64 = 7;
const QUIEN_DECIDE_FINANZAS: &str = "Martín (finanzas)";

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas nativas)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
struct LineaFactura {
    id: String,
    monto: u64,
    vence: Fecha,
    /// Días desde que venció: positivo si ya venció, negativo si falta.
    dias: i64,
}

#[derive(Clone, Debug, PartialEq)]
struct Cartera {
    total: u64,
    vencido: u64,
    lineas: Vec<LineaFactura>,
}

/// Lo que el cliente debe: facturas sin pagar, de la que vence antes a la que vence después.
fn cartera_de(facturas: &[Factura], cliente_id: &str, hoy: Fecha) -> Cartera {
    let mut lineas: Vec<LineaFactura> = facturas
        .iter()
        .filter(|f| f.cliente_id == cliente_id && !f.pagada)
        .map(|f| LineaFactura {
            id: f.id.clone(),
            monto: f.monto,
            vence: f.vence,
            dias: f.vence.dias_hasta(hoy),
        })
        .collect();
    lineas.sort_by_key(|l| l.vence);
    let total = lineas.iter().map(|l| l.monto).sum();
    let vencido = lineas.iter().filter(|l| l.dias > 0).map(|l| l.monto).sum();
    Cartera {
        total,
        vencido,
        lineas,
    }
}

fn texto_factura(linea: &LineaFactura) -> String {
    match linea.dias {
        0 => "Vence hoy".to_string(),
        d if d > 0 => format!(
            "Venció el {}, hace {}",
            linea.vence.texto_corto(),
            dias_texto(d)
        ),
        d => format!(
            "Vence el {}, en {}",
            linea.vence.texto_corto(),
            dias_texto(-d)
        ),
    }
}

fn tono_factura(linea: &LineaFactura) -> (Tono, &'static str) {
    if linea.dias > 0 {
        return (Tono::Riesgo, "Vencida");
    }
    if linea.dias >= -DIAS_POR_VENCER {
        return (Tono::Atencion, "Por vencer");
    }
    (Tono::Neutro, "Al corriente")
}

/// Qué se le ofrece a Sofía cuando Ventas no ve la cartera, según la regla de Finanzas a Ventas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SalidaCartera {
    /// La regla está propuesta con un nivel que abre la cartera: se puede pedir el sí aquí mismo.
    PedirAqui,
    /// Martín rechazó la regla: pedirlo otra vez no cambia nada.
    Rechazada,
    /// El nivel de la regla es Nunca: aunque Martín diga que sí, la cartera sigue cerrada.
    EnNunca,
    /// Cualquier otro caso (no hay regla, o ya está aprobada y abierta).
    Otro,
}

/// Qué salida tiene la cartera cerrada. Mira la regla tal como está, sin suponer un sí.
pub(super) fn salida_de_cartera(reglas: &[ReglaCompartir]) -> SalidaCartera {
    let Some(regla) = regla_de_cartera(reglas) else {
        return SalidaCartera::Otro;
    };
    match (regla.estado, regla.nivel) {
        (EstadoRegla::Rechazada, _) => SalidaCartera::Rechazada,
        (EstadoRegla::Propuesta | EstadoRegla::Aprobada, Nivel::Nunca) => SalidaCartera::EnNunca,
        (EstadoRegla::Propuesta, _) => SalidaCartera::PedirAqui,
        (EstadoRegla::Aprobada, _) => SalidaCartera::Otro,
    }
}

/// Lo que se lee cuando Martín ya dijo que no (también en la tarjeta de cartera de /inicio).
pub(super) const MARTIN_NO_COMPARTE: &str = "Martín no comparte la cartera con Ventas.";
/// Lo que se lee cuando el nivel es Nunca: el cambio se hace en Permisos (también en /inicio).
pub(super) const CAMBIA_EL_NIVEL: &str = "Cambia el nivel de la cartera en Permisos.";

/// Lo que dice la tarjeta "Todavía no veo la cartera" en cada salida.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TextoBloqueo {
    estado: &'static str,
    ayuda: &'static str,
    /// Si "Ir a Permisos" es el botón principal (cuando no hay pedido en sitio).
    permisos_primario: bool,
}

fn texto_de_bloqueo(salida: SalidaCartera) -> TextoBloqueo {
    const SIN_NUMERO: &str = "Sin saber cuánto debe, no puedo recomendarte un descuento firme.";
    match salida {
        SalidaCartera::PedirAqui => TextoBloqueo {
            estado: "Celia propuso compartirla, pero Finanzas todavía no dice que sí.",
            ayuda: "Sin saber cuánto debe, no puedo recomendarte un descuento firme. Pide el sí de Martín aquí abajo y vuelvo con el número.",
            permisos_primario: false,
        },
        SalidaCartera::Rechazada => TextoBloqueo {
            estado: MARTIN_NO_COMPARTE,
            ayuda: SIN_NUMERO,
            permisos_primario: true,
        },
        SalidaCartera::EnNunca => TextoBloqueo {
            estado: "El nivel de la cartera está en Nunca. Cámbialo en Permisos.",
            ayuda: SIN_NUMERO,
            permisos_primario: true,
        },
        SalidaCartera::Otro => TextoBloqueo {
            estado: "Finanzas no la comparte con Ventas.",
            ayuda: SIN_NUMERO,
            permisos_primario: true,
        },
    }
}

/// El nivel que pide el pedido: el de la regla propuesta (resumen o completa). Si no hay regla, o
/// su nivel es Nunca, se pide la cartera completa.
fn nivel_del_pedido(reglas: &[ReglaCompartir]) -> Nivel {
    regla_de_cartera(reglas)
        .map(|r| r.nivel)
        .filter(|n| *n != Nivel::Nunca)
        .unwrap_or(Nivel::Completo)
}

/// Lo que se le pide compartir a Martín, con el artículo: depende del nivel de la regla.
fn objeto_del_pedido(nivel: Nivel) -> &'static str {
    match nivel {
        Nivel::SoloResumen => "el resumen de la cartera",
        Nivel::Completo | Nivel::Nunca => "la cartera por cliente",
    }
}

/// El pedido de la cartera, con el mismo texto que lo que Martín aprueba en Permisos: compartir con
/// Ventas lo que dice el nivel de la regla. Conserva el id, a quien decide y las fuentes del motor.
fn pedido_claro_de_cartera(motor: &Accion, decision: &DecisionDescuento, nivel: Nivel) -> Accion {
    let objeto = objeto_del_pedido(nivel);
    Accion {
        asunto: format!("¿Compartimos {objeto} con Ventas?"),
        cuerpo: format!(
            "Martín, {} pide {} de descuento en su próximo pedido y Ventas todavía no ve su cartera. ¿Nos das tu sí para compartir {objeto} con Ventas? Gracias, Sofía",
            decision.cliente.nombre,
            pct_texto(decision.pedido_pct)
        ),
        ..motor.clone()
    }
}

/// La condición que se lee en la recomendación. Si ya no se puede pedir la cartera (regla
/// rechazada o nivel Nunca), la del motor ("que Martín confirme...") no tiene salida: se cambia por
/// lo que sí hay que hacer. En los demás casos queda la del motor.
fn condicion_visible(
    condicion: Option<String>,
    cartera_visible: bool,
    salida: SalidaCartera,
) -> Option<String> {
    let condicion = condicion?;
    if cartera_visible {
        return Some(condicion);
    }
    Some(match salida {
        SalidaCartera::Rechazada => "Que Martín comparta la cartera con Ventas.".to_string(),
        SalidaCartera::EnNunca => CAMBIA_EL_NIVEL.to_string(),
        SalidaCartera::PedirAqui | SalidaCartera::Otro => condicion,
    })
}

/// El pedido de sí a Martín (finanzas), escrito solo con los datos de la decisión.
fn pedido_a_finanzas(decision: &DecisionDescuento) -> Accion {
    let cliente = &decision.cliente;
    let condicion = decision
        .condicion
        .as_ref()
        .map(|c| format!("Condición: {c}\n\n"))
        .unwrap_or_default();
    let razones = if decision.razones.is_empty() {
        String::new()
    } else {
        let puntos: Vec<String> = decision.razones.iter().map(|r| format!("- {r}")).collect();
        format!("Lo que veo:\n{}\n\n", puntos.join("\n"))
    };
    Accion {
        id: format!("descuento-{}-finanzas", cliente.id),
        tipo: TipoAccion::PedirAprobacion,
        agente: "Truffle".to_string(),
        para: QUIEN_DECIDE_FINANZAS.to_string(),
        asunto: format!(
            "¿Aprobamos {} a {}?",
            pct_texto(decision.recomendado_pct),
            cliente.nombre
        ),
        cuerpo: format!(
            "Hola, Martín.\n\n{} ({}) pidió {} de descuento en su próximo pedido y recomiendo ofrecerle {}.\n\n{condicion}{razones}¿Me das tu sí?\n\nSofía",
            cliente.contacto,
            cliente.nombre,
            pct_texto(decision.pedido_pct),
            pct_texto(decision.recomendado_pct),
        ),
        fuentes: decision.fuentes.clone(),
        requiere_si_de: Some(QUIEN_DECIDE_FINANZAS.to_string()),
    }
}

/// Las dos acciones de la pantalla: (pedido de sí a finanzas, mensaje al cliente).
/// El pedido solo se arma si hay algo que aprobar y la cartera está a la vista.
fn acciones_de(
    decision: &DecisionDescuento,
    cartera_visible: bool,
    salida: SalidaCartera,
    nivel_pedido: Nivel,
) -> (Option<Accion>, Option<Accion>) {
    let armar_pedido = decision.recomendado_pct > 0 && cartera_visible;
    match decision.borrador.clone() {
        // El pedido de la cartera solo se ofrece cuando Martín todavía puede decir que sí.
        Some(b) if b.tipo == TipoAccion::PedirAprobacion => (
            (salida == SalidaCartera::PedirAqui)
                .then(|| pedido_claro_de_cartera(&b, decision, nivel_pedido)),
            None,
        ),
        Some(b) => (armar_pedido.then(|| pedido_a_finanzas(decision)), Some(b)),
        None => (armar_pedido.then(|| pedido_a_finanzas(decision)), None),
    }
}

/// Texto del botón que abre el pedido de sí.
fn texto_boton_pedido(pedido: &Accion) -> String {
    let quien = pedido.requiere_si_de.as_deref().unwrap_or("quien decide");
    format!("Revisar el pedido a {quien}")
}

const TEXTO_BOTON_MENSAJE: &str = "Revisar el mensaje";
const TEXTO_ATAJO_MENSAJE: &str = "Ir al mensaje";

/// Texto del atajo del teléfono. Va distinto al botón de "Lo que sigue" para que no haya dos
/// controles con el mismo nombre accesible.
fn texto_atajo_pedido(pedido: &Accion) -> String {
    let quien = pedido.requiere_si_de.as_deref().unwrap_or("quien decide");
    format!("Ir al pedido a {quien}")
}

/// El pedido resuelve la tarea de la pantalla, así que es el botón principal con o sin cartera. El
/// mensaje solo lo es cuando no hay pedido antes.
fn paso_es_principal(es_pedido: bool, hay_pedido: bool) -> bool {
    es_pedido || !hay_pedido
}

/// Los ids de las acciones de "Lo que sigue", con o sin cartera: a ellas se les sigue el foco.
fn ids_vigilados(pedido: Option<&Accion>, mensaje: Option<&Accion>) -> Vec<String> {
    [pedido, mensaje]
        .into_iter()
        .flatten()
        .map(|a| a.id.clone())
        .collect()
}

/// A dónde va el foco cuando una acción cambia de estado: al título de "Lo que sigue", porque el
/// botón que lo tenía se desmonta. Pasa al mandar o descartar (el botón del pedido se va) y al
/// deshacer un descarte (se va "Deshacer" y el pedido vuelve). Sin cambio, no se mueve.
fn foco_tras_revision(antes: &[Revision], ahora: &[Revision]) -> Option<&'static str> {
    antes
        .iter()
        .zip(ahora)
        .any(|(a, b)| {
            debe_mover_foco(*a == Revision::Pendiente, *b == Revision::Pendiente)
                || (*a == Revision::Descartada && *b == Revision::Pendiente)
        })
        .then_some(ID_LO_QUE_SIGUE)
}

/// El primer paso de "Lo que sigue" con el texto de su botón: el pedido de sí si hay, si no el
/// mensaje. En teléfono ese botón se repite bajo la recomendación, porque con la cartera abierta
/// la lista "Por qué" es larga y "Lo que sigue" queda muy abajo. Con la cartera cerrada no hay
/// lista, el paso queda a unos 240 px y repetirlo solo duplica el botón.
fn primer_paso(
    pedido: Option<&Accion>,
    mensaje: Option<&Accion>,
    cartera_visible: bool,
) -> Option<(Accion, String)> {
    if !cartera_visible {
        return None;
    }
    match (pedido, mensaje) {
        (Some(p), _) => Some((p.clone(), texto_atajo_pedido(p))),
        (None, Some(m)) => Some((m.clone(), TEXTO_ATAJO_MENSAJE.to_string())),
        (None, None) => None,
    }
}

/// Lo que se muestra como "Recomiendo": el porcentaje, o por qué todavía no hay uno.
fn recomendado_texto(pct: u8, cartera_visible: bool) -> (String, Tono) {
    if pct > 0 {
        return (pct_texto(pct), Tono::Bien);
    }
    if cartera_visible {
        return ("Ninguno".to_string(), Tono::Riesgo);
    }
    ("Aún no".to_string(), Tono::Atencion)
}

// ---------------------------------------------------------------------------
// Espera del "sí" de Martín cuando la cartera no está compartida
// ---------------------------------------------------------------------------

/// Lo que dice el aviso de arriba mientras Martín (finanzas) mira el pedido.
const AVISO_ESPERA: &str = "Martín (finanzas) está mirando tu pedido";

/// ¿El aviso de espera de Martín se calla? Sí cuando el pedido ya salió: entonces se anuncia
/// "Quedó en la Bandeja" y los dos avisos juntos competirían.
fn espera_sin_voz(revision_del_pedido: Revision) -> bool {
    revision_del_pedido == Revision::Aprobada
}

/// Qué hacer con un pedido de la cartera según en qué va.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PasoEspera {
    Nada,
    /// Empezar la espera simulada del sí de Martín.
    Iniciar,
    /// El pedido quedó mandado en una visita anterior y ya no hay espera: volver a como estaba.
    Limpiar,
}

/// La cartera tal como la comparte Finanzas con Ventas, si existe esa regla.
fn regla_de_cartera(reglas: &[ReglaCompartir]) -> Option<&ReglaCompartir> {
    reglas.iter().find(|r| {
        r.de == Area::Finanzas
            && r.a == Area::Ventas
            && r.dato.to_lowercase().contains(DATO_CARTERA)
    })
}

/// El id del pedido que pide la cartera a Martín: solo existe mientras la cartera está cerrada.
fn pedido_de_cartera(
    decision: &DecisionDescuento,
    nivel: Nivel,
    salida: SalidaCartera,
) -> Option<String> {
    if nivel != Nivel::Nunca || salida != SalidaCartera::PedirAqui {
        return None;
    }
    decision
        .borrador
        .as_ref()
        .filter(|b| b.tipo == TipoAccion::PedirAprobacion)
        .map(|b| b.id.clone())
}

/// Qué toca hacer: arrancar la espera cuando el pedido se manda con la cartera cerrada, o
/// limpiar el pedido si se encuentra mandado al abrir la pantalla sin que haya espera.
fn paso_espera(
    pedido_mandado: bool,
    cartera_visible: bool,
    esperando: bool,
    al_abrir: bool,
) -> PasoEspera {
    if !pedido_mandado || cartera_visible || esperando {
        return PasoEspera::Nada;
    }
    if al_abrir {
        return PasoEspera::Limpiar;
    }
    PasoEspera::Iniciar
}

/// Lo que cambia cuando llega el sí simulado de Martín.
#[derive(Clone, Debug, PartialEq)]
struct FinEspera {
    reglas: Vec<ReglaCompartir>,
    esperando: Vec<String>,
    aprobadas: Vec<String>,
}

/// Llega el sí: la regla de la cartera queda aprobada, el pedido sale de la espera y de las
/// acciones aprobadas (el número nuevo trae su propio pedido). None si ya no se esperaba (hubo
/// un reinicio). Devuelve valores nuevos.
fn terminar_espera(
    reglas: &[ReglaCompartir],
    esperando: &[String],
    aprobadas: &[String],
    id: &str,
) -> Option<FinEspera> {
    if !esperando.iter().any(|e| e == id) {
        return None;
    }
    let reglas = match regla_de_cartera(reglas) {
        Some(r) if r.estado == EstadoRegla::Propuesta => aprobar(reglas, &r.id),
        _ => reglas.to_vec(),
    };
    Some(FinEspera {
        reglas,
        esperando: sin_id(esperando, id),
        aprobadas: sin_id(aprobadas, id),
    })
}

/// Lo que pasa en la pantalla cuando cambia el nivel de la cartera mientras está abierta.
#[derive(Clone, Debug, PartialEq, Eq)]
enum TrasNivel {
    Nada,
    /// Llegó el sí de Martín: la línea que se lee y se anuncia.
    LlegoElSi(String),
    /// La cartera volvió a cerrarse (reinicio): la línea ya no aplica.
    SeCerro,
}

fn tras_cambio_de_nivel(antes: Nivel, ahora: Nivel, cliente: &str) -> TrasNivel {
    match (antes == Nivel::Nunca, ahora == Nivel::Nunca) {
        (true, false) => TrasNivel::LlegoElSi(format!(
            "Martín dijo que sí. Ya veo la cartera de {cliente}."
        )),
        (false, true) => TrasNivel::SeCerro,
        _ => TrasNivel::Nada,
    }
}

/// Sigue el pedido de la cartera: al mandarlo arranca la espera del sí de Martín, y si al abrir la
/// pantalla aparece mandado sin espera (se recargó a mitad), lo deja como estaba antes de mandarlo.
fn vigilar_espera(estado: EstadoApp, id: String, cartera_visible: bool) {
    Effect::new(move |previo: Option<()>| {
        let mandado = estado
            .acciones_aprobadas
            .with(|a| a.iter().any(|x| x == &id));
        let esperando = estado.esperando_si.with(|e| e.iter().any(|x| x == &id));
        match paso_espera(mandado, cartera_visible, esperando, previo.is_none()) {
            PasoEspera::Nada => {}
            PasoEspera::Limpiar => estado.acciones_aprobadas.update(|a| *a = sin_id(a, &id)),
            PasoEspera::Iniciar => {
                estado.esperando_si.update(|e| *e = con_id(e, &id));
                let id = id.clone();
                set_timeout(
                    move || llega_el_si(estado, &id),
                    Duration::from_millis(ESPERA_BANDEJA_MS),
                );
            }
        }
    });
}

/// Pasó la espera: Martín dijo que sí a la cartera. Todo se aplica al estado compartido, así la
/// pantalla se actualiza sola. Si hubo un reinicio mientras tanto, no hace nada.
fn llega_el_si(estado: EstadoApp, id: &str) {
    let (Some(reglas), Some(esperando), Some(aprobadas)) = (
        estado.reglas.try_get_untracked(),
        estado.esperando_si.try_get_untracked(),
        estado.acciones_aprobadas.try_get_untracked(),
    ) else {
        return;
    };
    let Some(fin) = terminar_espera(&reglas, &esperando, &aprobadas, id) else {
        return;
    };
    // El pedido sale de las aprobadas antes de que la regla cambie, para que no se reabra la espera.
    let _ = estado.acciones_aprobadas.try_set(fin.aprobadas);
    let _ = estado.esperando_si.try_set(fin.esperando);
    let _ = estado.reglas.try_set(fin.reglas);
}

fn cita_decision(decision: &Decision) -> Cita {
    Cita {
        registro_id: decision.id.clone(),
        fuente: Fuente::Reunion,
        ubicacion: format!("{}, {}", decision.origen, decision.fecha.texto_corto()),
        detalle: decision
            .minuto
            .map(|m| format!("minuto {m}"))
            .unwrap_or_default(),
    }
}

fn decisiones_de_precio(decisiones: &[Decision]) -> Vec<Decision> {
    decisiones
        .iter()
        .filter(|d| d.titulo.to_lowercase().contains("precio"))
        .cloned()
        .collect()
}

fn cita_cartera(documentos: &[Documento], hoy: Fecha) -> Option<Cita> {
    let doc = documentos
        .iter()
        .find(|d| d.nombre.to_lowercase().contains(DATO_CARTERA))?;
    let detalle = match doc.actualizado {
        Some(f) if f == hoy => "actualizada hoy".to_string(),
        Some(f) => format!("actualizada el {}", f.texto_corto()),
        None => String::new(),
    };
    Some(Cita {
        registro_id: doc.id.clone(),
        fuente: Fuente::Drive,
        ubicacion: format!("{} > {}", doc.ruta, doc.nombre),
        detalle,
    })
}

// ---------------------------------------------------------------------------
// Pantalla
// ---------------------------------------------------------------------------

#[component]
pub fn Descuento() -> impl IntoView {
    let estado = EstadoApp::usar();
    let listo = usar_listo();
    let cliente = Memo::new(move |_| {
        estado.corpus.with_value(|c| {
            c.clientes
                .iter()
                .find(|x| x.nombre.contains(NOMBRE_CLIENTE))
                .cloned()
        })
    });
    // Lee las reglas dentro del memo: si Martín aprueba la cartera en Permisos, la pantalla se actualiza.
    let nivel = Memo::new(move |_| {
        estado
            .reglas
            .with(|r| nivel_para(r, Area::Finanzas, Area::Ventas, DATO_CARTERA))
    });
    let decision = Memo::new(move |_| {
        let id = cliente.get()?.id;
        estado.corpus.with_value(|c| {
            estado
                .reglas
                .with(|r| evaluar_descuento(c, &id, PEDIDO_PCT, HOY, r))
        })
    });
    view! {
        <AppShell>
            {move || match cliente.get() {
                Some(c) => {
                    view! { <ContenidoDescuento cliente=c decision=decision nivel=nivel listo=listo /> }
                        .into_any()
                }
                None => view! { <SinCliente /> }.into_any(),
            }}
        </AppShell>
    }
}

#[component]
fn SinCliente() -> impl IntoView {
    view! {
        <Title text="Decidir un descuento · Mycelium" />
        <Encabezado
            etiqueta="Decidir un descuento".to_string()
            titulo="No encuentro al cliente".to_string()
            bajada="El cliente que pide el descuento no está en tu cerebro. Pregúntale a tu cerebro para buscarlo.".to_string()
        />
        <Tarjeta>
            <div class="fila-h">
                <A href="/preguntale" attr:class="boton boton-primario">
                    "Pregúntale a tu cerebro"
                </A>
            </div>
        </Tarjeta>
    }
}

#[component]
fn ContenidoDescuento(
    cliente: Cliente,
    decision: Memo<Option<DecisionDescuento>>,
    nivel: Memo<Nivel>,
    listo: ReadSignal<bool>,
) -> impl IntoView {
    let pct = pct_texto(PEDIDO_PCT);
    let bajada = format!(
        "{} pidió {pct} de descuento en su próximo pedido. Cruzo la cartera, la lista de precios, el comité y su último mensaje.",
        cliente.contacto
    );
    // Esta región ya está montada cuando llega el sí, así los lectores de pantalla la anuncian.
    let aviso = RwSignal::new(None::<String>);
    let nombre_cliente = cliente.nombre.clone();
    Effect::new(move |previo: Option<Nivel>| {
        let ahora = nivel.get();
        if let Some(antes) = previo {
            match tras_cambio_de_nivel(antes, ahora, &nombre_cliente) {
                TrasNivel::Nada => {}
                TrasNivel::SeCerro => aviso.set(None),
                TrasNivel::LlegoElSi(linea) => {
                    aviso.set(Some(linea));
                    enfocar_titulo(ID_VEREDICTO);
                }
            }
        }
        ahora
    });
    view! {
        <Title text="Decidir un descuento · Mycelium" />
        <div>
            <Encabezado
                etiqueta="Decidir un descuento".to_string()
                titulo=format!("¿Puedo darle {pct} a {}?", cliente.nombre)
                bajada=bajada
            />
            <p
                class="texto-2"
                role="status"
                style=move || if aviso.with(Option::is_some) { "margin-top: 12px" } else { "" }
            >
                {move || aviso.get().map(|t| view! { <Estado texto=t tono=Tono::Bien /> })}
            </p>
        </div>
        <Show
            when=move || listo.get()
            fallback=|| {
                view! {
                    <Pensando texto="Truffle y Reishi están cruzando cartera, precios y comité".to_string() />
                }
            }
        >
            {move || match decision.get() {
                Some(d) => view! { <Decidido decision=d nivel=nivel.get() /> }.into_any(),
                None => view! { <SinDecision /> }.into_any(),
            }}
        </Show>
    }
}

/// El motor no devolvió una decisión: se dice y se ofrece otro camino.
#[component]
fn SinDecision() -> impl IntoView {
    view! {
        <Tarjeta titulo="No pude armar la decisión".to_string()>
            <p class="texto-2">
                "Me falta información de este cliente en el cerebro. Pregúntale a tu cerebro qué sabe de su cuenta."
            </p>
            <div class="fila-h">
                <A href="/preguntale" attr:class="boton boton-primario">
                    "Pregúntale a tu cerebro"
                </A>
            </div>
        </Tarjeta>
    }
}

#[component]
fn Decidido(decision: DecisionDescuento, nivel: Nivel) -> impl IntoView {
    let estado = EstadoApp::usar();
    let visible = nivel != Nivel::Nunca;
    let salida = estado.reglas.with_untracked(|r| salida_de_cartera(r));
    let id_pedido_cartera = pedido_de_cartera(&decision, nivel, salida);
    if let Some(id) = id_pedido_cartera.clone() {
        vigilar_espera(estado, id, visible);
    }
    let nombre = decision.cliente.nombre.clone();
    let cartera = visible.then(|| {
        estado.corpus.with_value(|c| {
            (
                cartera_de(&c.facturas, &decision.cliente.id, HOY),
                cita_cartera(&c.documentos, HOY),
            )
        })
    });
    let comite: Vec<Decision> = estado
        .corpus
        .with_value(|c| decisiones_de_precio(&c.decisiones));
    let nivel_pedido = estado.reglas.with_untracked(|r| nivel_del_pedido(r));
    let (pedido, mensaje) = acciones_de(&decision, visible, salida, nivel_pedido);
    let pedido = pedido.map(|a| legible(estado, a));
    let hay_pedido = pedido.is_some();
    let atajo = primer_paso(pedido.as_ref(), mensaje.as_ref(), visible);
    let vigilados = ids_vigilados(pedido.as_ref(), mensaje.as_ref());
    let paso_pedido = pedido.map(|a| {
        let quien = a
            .requiere_si_de
            .clone()
            .unwrap_or_else(|| "quien decide".to_string());
        view! {
            <PasoAccion
                numero=1
                titulo=a.asunto.clone()
                detalle=format!("Para {quien}. Hasta que responda, no se le ofrece nada a {nombre}.")
                boton=texto_boton_pedido(&a)
                accion=a
                principal=paso_es_principal(true, true)
            />
        }
    });
    let paso_mensaje = mensaje.map(|a| {
        let detalle = if hay_pedido {
            format!(
                "Va por {}. Envíalo cuando finanzas diga sí.",
                canal_texto(a.tipo)
            )
        } else {
            format!("Va por {}. Revísalo y envíalo tú.", canal_texto(a.tipo))
        };
        view! {
            <PasoAccion
                numero=if hay_pedido { 2 } else { 1 }
                titulo=format!("Deja listo el mensaje para {}", sin_correo(&a.para))
                detalle=detalle
                boton=TEXTO_BOTON_MENSAJE.to_string()
                accion=a
                principal=paso_es_principal(false, hay_pedido)
            />
        }
    });
    let hay_pasos = paso_pedido.is_some() || paso_mensaje.is_some();
    let separador = hay_pedido && paso_mensaje.is_some();
    let fuentes = decision.fuentes.clone();

    view! {
        <div class="dos-columnas">
            <div class="pila">
                {(!visible)
                    .then(|| {
                        view! { <CarteraBloqueada nombre=nombre.clone() pedido_id=id_pedido_cartera.clone() /> }
                    })}
                <Veredicto decision=decision.clone() cartera_visible=visible salida=salida />
                {atajo.map(|(accion, texto)| view! { <AtajoPaso accion=accion texto=texto /> })}
                {hay_pasos
                    .then(|| {
                        view! {
                            <section class="tarjeta subir" aria-labelledby=ID_LO_QUE_SIGUE>
                                <FocoLoQueSigue ids=vigilados />
                                <h2 class="titulo-m" id=ID_LO_QUE_SIGUE tabindex="-1" style="outline: none">"Lo que sigue"</h2>
                                {paso_pedido} {separador.then(|| view! { <hr class="separador" /> })}
                                {paso_mensaje}
                                <p class="texto-3">
                                    "Nada sale sin tu sí. Mycelium deja borradores y pedidos: tú envías."
                                </p>
                            </section>
                        }
                    })}
            </div>
            <div class="pila">
                {cartera
                    .map(|(c, cita)| {
                        view! { <CarteraVisible nombre=nombre.clone() cartera=c cita=cita nivel=nivel /> }
                    })}
                <Comite decisiones=comite />
                {(!fuentes.is_empty())
                    .then(|| view! { <Tarjeta>
                        <DeDondeSalio citas=fuentes />
                    </Tarjeta> })}
            </div>
        </div>
    }
}

/// La recomendación: lo que pide, lo que se recomienda, la condición y las razones.
#[component]
fn Veredicto(
    decision: DecisionDescuento,
    cartera_visible: bool,
    salida: SalidaCartera,
) -> impl IntoView {
    let condicion = condicion_visible(decision.condicion, cartera_visible, salida).map(|c| {
        view! {
            <div class="tarjeta-plana pila">
                <span class="etiqueta">"Condición"</span>
                <p class="texto"><TextoConCodigos texto=c.clone() /></p>
            </div>
        }
    });
    let (texto_recomendado, tono_recomendado) =
        recomendado_texto(decision.recomendado_pct, cartera_visible);
    view! {
        <section class="tarjeta subir" aria-labelledby=ID_VEREDICTO>
            <span class="etiqueta">"Lo que recomienda tu cerebro"</span>
            <h2 class="titulo-l" id=ID_VEREDICTO tabindex="-1" style="outline: none">
                <TextoConCodigos texto=decision.veredicto.clone() />
            </h2>
            <div class="fila-h" style="gap: 32px">
                <div class="pila" style="gap: 4px">
                    <span class="texto-3">"Pide"</span>
                    <span class="cifra">{pct_texto(decision.pedido_pct)}</span>
                </div>
                <div class="pila" style="gap: 4px">
                    <span class="texto-3">"Recomiendo"</span>
                    <span class=format!("cifra {}", clase_tono(tono_recomendado))>{texto_recomendado}</span>
                </div>
            </div>
            {condicion}
            <h3 class="titulo-s">"Por qué"</h3>
            <Puntos items=decision.razones vacio="No hay razones registradas." />
        </section>
    }
}

/// Id del título de "Lo que sigue": a donde va el foco cuando el primer paso se resuelve.
const ID_LO_QUE_SIGUE: &str = "lo-que-sigue-titulo";
/// Id del título de la recomendación: a donde va el foco cuando llega el sí de Martín.
const ID_VEREDICTO: &str = "veredicto-titulo";

/// ¿El atajo acaba de resolverse? Solo al pasar de pendiente a resuelto el foco se mueve.
fn debe_mover_foco(antes_pendiente: bool, ahora_pendiente: bool) -> bool {
    antes_pendiente && !ahora_pendiente
}

/// Espera antes de mover el foco: la hoja de aprobación ya se cerró y devolvió el foco a su botón
/// (que se desmontó), así que este movimiento es el último y es el que se queda.
const ESPERA_FOCO: Duration = Duration::from_millis(60);

/// Lleva el foco a un título (con tabindex="-1") y lo trae a la vista, cuando la vista ya se pintó.
/// Sirve en teléfono y en computadora: si el título no existe, no hace nada.
fn enfocar_titulo(id: &'static str) {
    set_timeout(
        move || {
            let Some(titulo) = document()
                .get_element_by_id(id)
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                return;
            };
            let _ = titulo.focus();
            titulo.scroll_into_view();
        },
        ESPERA_FOCO,
    );
}

/// Cuando una acción de "Lo que sigue" se manda o se descarta, el botón que tenía el foco se
/// desmonta: el foco pasa al título del bloque. Vive aquí y no en el atajo del teléfono, porque el
/// atajo no se monta con la cartera cerrada y el foco caía en BODY. No pinta nada.
#[component]
fn FocoLoQueSigue(ids: Vec<String>) -> impl IntoView {
    let estado = EstadoApp::usar();
    Effect::new(move |previo: Option<Vec<Revision>>| {
        let ahora: Vec<Revision> = estado.acciones_aprobadas.with(|ap| {
            estado.acciones_descartadas.with(|de| {
                ids.iter()
                    .map(|id| revision_de(ap, de, id))
                    .collect::<Vec<_>>()
            })
        });
        if let Some(destino) = previo
            .as_deref()
            .and_then(|antes| foco_tras_revision(antes, &ahora))
        {
            enfocar_titulo(destino);
        }
        ahora
    });
}

/// El botón del primer paso, repetido bajo la recomendación solo en teléfono y mientras la acción
/// siga pendiente (después el resultado ya se lee en "Lo que sigue").
#[component]
fn AtajoPaso(accion: Accion, texto: String) -> impl IntoView {
    let estado = EstadoApp::usar();
    let id = accion.id.clone();
    let pendiente = Memo::new(move |_| {
        revision_de(
            &estado.acciones_aprobadas.get(),
            &estado.acciones_descartadas.get(),
            &id,
        ) == Revision::Pendiente
    });
    view! {
        <div class="solo-telefono">
            {move || {
                pendiente
                    .get()
                    .then(|| view! { <AccionRevisable accion=accion.clone() texto=texto.clone() foco_en_la_pagina=true /> })
            }}
        </div>
    }
}

/// Un paso de "Lo que sigue": qué hacer, por qué y el botón que abre el panel de aprobación.
#[component]
fn PasoAccion(
    numero: u8,
    titulo: String,
    detalle: String,
    boton: String,
    accion: Accion,
    #[prop(optional)] principal: bool,
) -> impl IntoView {
    view! {
        <div class="pila">
            <span class="etiqueta">{format!("Paso {numero}")}</span>
            <span class="fila-titulo"><TextoConCodigos texto=titulo.clone() /></span>
            <span class="fila-sub"><TextoConCodigos texto=detalle.clone() /></span>
            <AccionRevisable accion=accion texto=boton principal=principal foco_en_la_pagina=true />
        </div>
    }
}

/// Finanzas no comparte la cartera: se dice por qué y cómo seguir, sin ningún monto.
#[component]
fn CarteraBloqueada(nombre: String, pedido_id: Option<String>) -> impl IntoView {
    let estado = EstadoApp::usar();
    let texto = move || {
        estado
            .reglas
            .with(|r| texto_de_bloqueo(salida_de_cartera(r)))
    };
    // Mientras Martín mira el pedido no hay nada que hacer en Permisos: solo se espera.
    let esperando = {
        let pedido_id = pedido_id.clone();
        move || {
            pedido_id
                .as_ref()
                .is_some_and(|id| estado.esperando_si.with(|e| e.iter().any(|x| x == id)))
        }
    };
    // Si el pedido ya salió, su mensaje ("Quedó en la Bandeja") es el que se anuncia.
    let sin_voz = move || {
        pedido_id.as_ref().is_some_and(|id| {
            espera_sin_voz(revision_de(
                &estado.acciones_aprobadas.get(),
                &estado.acciones_descartadas.get(),
                id,
            ))
        })
    };
    view! {
        <Tarjeta titulo=format!("Todavía no veo la cartera de {nombre}")>
            {move || {
                if esperando() {
                    return view! { <Pensando texto=AVISO_ESPERA.to_string() mudo=sin_voz() /> }.into_any();
                }
                let t = texto();
                let clase = if t.permisos_primario {
                    "boton boton-primario"
                } else {
                    "boton boton-fantasma"
                };
                view! {
                    <Estado texto=t.estado.to_string() tono=Tono::Atencion />
                    <p class="texto-2">{t.ayuda}</p>
                    <div class="fila-h">
                        <A href="/permisos?desde=descuento" attr:class=clase>
                            "Ir a Permisos"
                        </A>
                    </div>
                }
                    .into_any()
            }}
        </Tarjeta>
    }
}

/// La cartera tal como Finanzas la comparte: completa o solo el resumen de lo vencido.
#[component]
fn CarteraVisible(
    nombre: String,
    cartera: Cartera,
    cita: Option<Cita>,
    nivel: Nivel,
) -> impl IntoView {
    let clase_vencido = clase_tono(if cartera.vencido > 0 {
        Tono::Riesgo
    } else {
        Tono::Bien
    });
    let detalle = if nivel == Nivel::Completo {
        let filas = cartera
            .lineas
            .iter()
            .map(|l| {
                let (tono, etiqueta) = tono_factura(l);
                let monto = pesos(l.monto);
                view! {
                    <Fila titulo=l.id.clone() subtitulo=texto_factura(l)>
                        <div class="pila" style="gap: 2px; align-items: flex-end">
                            <span class="texto">{monto}</span>
                            <Estado texto=etiqueta.to_string() tono=tono />
                        </div>
                    </Fila>
                }
            })
            .collect_view();
        view! {
            <div class="fila-h" style="gap: 32px">
                <div class="pila" style="gap: 4px">
                    <span class="texto-3">"Debe en total"</span>
                    <span class="cifra">{pesos(cartera.total)}</span>
                </div>
                <div class="pila" style="gap: 4px">
                    <span class="texto-3">"De eso, vencido"</span>
                    <span class=format!("cifra {clase_vencido}")>{pesos(cartera.vencido)}</span>
                </div>
            </div>
            <div>{filas}</div>
        }
        .into_any()
    } else {
        view! {
            <div class="pila" style="gap: 4px">
                <span class="texto-3">"Vencido"</span>
                <span class=format!("cifra {clase_vencido}")>{pesos(cartera.vencido)}</span>
            </div>
            <p class="texto-3">"Finanzas comparte solo el resumen, sin el detalle por factura."</p>
        }
        .into_any()
    };
    view! {
        <Tarjeta titulo=format!("Cartera de {nombre}")>
            {detalle} {cita.map(|c| view! { <div class="fuentes"><ChipFuente cita=c /></div> })}
        </Tarjeta>
    }
}

/// La decisión del comité sobre el precio, con su fecha y minuto.
#[component]
fn Comite(decisiones: Vec<Decision>) -> impl IntoView {
    if decisiones.is_empty() {
        return ().into_any();
    }
    let filas = decisiones
        .into_iter()
        .map(|d| {
            let cita = cita_decision(&d);
            view! {
                <div class="pila">
                    <p class="texto"><TextoConCodigos texto=d.titulo.clone() /></p>
                    <div class="fuentes">
                        <ChipFuente cita=cita />
                    </div>
                </div>
            }
        })
        .collect_view();
    view! { <Tarjeta titulo="Lo que decidió el comité".to_string()>{filas}</Tarjeta> }.into_any()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use memoria::model::{Area, Documento, EstadoRegla, Nivel};
    use memoria::permisos::{rechazar, reglas_propuestas};

    fn factura(id: &str, cliente: &str, monto: u64, vence: Fecha, pagada: bool) -> Factura {
        Factura {
            id: id.to_string(),
            cliente_id: cliente.to_string(),
            monto,
            emitida: Fecha::new(2026, 10, 1),
            vence,
            pagada,
        }
    }

    fn facturas() -> Vec<Factura> {
        vec![
            factura(
                "FAC-1032",
                "cafe-altura",
                10_500_000,
                Fecha::new(2026, 11, 28),
                false,
            ),
            factura(
                "FAC-1019",
                "cafe-altura",
                7_900_000,
                Fecha::new(2026, 11, 10),
                false,
            ),
            factura(
                "FAC-0900",
                "cafe-altura",
                3_000_000,
                Fecha::new(2026, 9, 1),
                true,
            ),
            factura(
                "FAC-2000",
                "casa-verde",
                1_000_000,
                Fecha::new(2026, 11, 1),
                false,
            ),
        ]
    }

    fn regla(estado: EstadoRegla, nivel: Nivel) -> ReglaCompartir {
        ReglaCompartir {
            id: "fin-ventas-cartera".to_string(),
            de: Area::Finanzas,
            a: Area::Ventas,
            dato: "Cartera por cliente".to_string(),
            nivel,
            dueno_id: "martin".to_string(),
            estado,
            por_que: "prueba".to_string(),
            revisa: "Amanita".to_string(),
        }
    }

    fn decision() -> DecisionDescuento {
        DecisionDescuento {
            cliente: Cliente {
                id: "cafe-altura".to_string(),
                nombre: "Café Altura".to_string(),
                segmento: "Cafetería".to_string(),
                contacto: "Martín Rey".to_string(),
                contacto_rol: "gerente".to_string(),
                ciudad: "Bogotá".to_string(),
                canal_preferido: Fuente::WhatsApp,
                etapa: memoria::model::Etapa::Ganado,
                valor: 0,
                ultimo_contacto: Fecha::new(2026, 11, 20),
                nuestro: true,
            },
            pedido_pct: 8,
            recomendado_pct: 5,
            veredicto: "No conviene darle 8 % todavía.".to_string(),
            razones: vec!["Razón uno".to_string(), "Razón dos".to_string()],
            condicion: Some("Que pague la FAC-1019 esta semana.".to_string()),
            borrador: None,
            fuentes: vec![Cita {
                registro_id: "r1".to_string(),
                fuente: Fuente::WhatsApp,
                ubicacion: "WhatsApp de Martín Rey, 20 de noviembre".to_string(),
                detalle: String::new(),
            }],
        }
    }

    #[test]
    fn la_cartera_suma_lo_abierto_y_separa_lo_vencido() {
        let c = cartera_de(&facturas(), "cafe-altura", HOY);
        assert_eq!(c.total, 18_400_000);
        assert_eq!(c.vencido, 7_900_000);
        let ids: Vec<&str> = c.lineas.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, vec!["FAC-1019", "FAC-1032"]);
        assert_eq!(c.lineas[0].dias, 13);
        assert_eq!(c.lineas[1].dias, -5);
    }

    #[test]
    fn la_cartera_de_un_cliente_sin_deuda_esta_vacia() {
        let c = cartera_de(&facturas(), "nadie", HOY);
        assert_eq!((c.total, c.vencido), (0, 0));
        assert!(c.lineas.is_empty());
    }

    #[test]
    fn cada_factura_dice_cuando_vence() {
        let c = cartera_de(&facturas(), "cafe-altura", HOY);
        assert_eq!(
            texto_factura(&c.lineas[0]),
            "Venció el 10 nov, hace 13 días"
        );
        assert_eq!(texto_factura(&c.lineas[1]), "Vence el 28 nov, en 5 días");
        let hoy = LineaFactura {
            id: "x".to_string(),
            monto: 1,
            vence: HOY,
            dias: 0,
        };
        assert_eq!(texto_factura(&hoy), "Vence hoy");
    }

    #[test]
    fn el_tono_de_la_factura_sigue_su_plazo() {
        let c = cartera_de(&facturas(), "cafe-altura", HOY);
        assert_eq!(tono_factura(&c.lineas[0]), (Tono::Riesgo, "Vencida"));
        assert_eq!(tono_factura(&c.lineas[1]), (Tono::Atencion, "Por vencer"));
        let lejos = LineaFactura {
            id: "x".to_string(),
            monto: 1,
            vence: HOY,
            dias: -30,
        };
        assert_eq!(tono_factura(&lejos), (Tono::Neutro, "Al corriente"));
    }

    #[test]
    fn el_bloqueo_explica_en_que_va_el_permiso() {
        let motivo = |reglas: &[ReglaCompartir]| texto_de_bloqueo(salida_de_cartera(reglas)).estado;
        let pendiente = [regla(EstadoRegla::Propuesta, Nivel::Completo)];
        assert_eq!(
            motivo(&pendiente),
            "Celia propuso compartirla, pero Finanzas todavía no dice que sí."
        );
        let rechazada = [regla(EstadoRegla::Rechazada, Nivel::Completo)];
        assert_eq!(
            motivo(&rechazada),
            "Martín no comparte la cartera con Ventas."
        );
        let nunca = [regla(EstadoRegla::Aprobada, Nivel::Nunca)];
        assert_eq!(
            motivo(&nunca),
            "El nivel de la cartera está en Nunca. Cámbialo en Permisos."
        );
        assert_eq!(motivo(&[]), "Finanzas no la comparte con Ventas.");
    }

    #[test]
    fn el_pedido_a_finanzas_sale_de_los_datos_de_la_decision() {
        let d = decision();
        let a = pedido_a_finanzas(&d);
        assert_eq!(a.tipo, TipoAccion::PedirAprobacion);
        assert_eq!(a.id, "descuento-cafe-altura-finanzas");
        assert_eq!(a.para, "Martín (finanzas)");
        assert_eq!(a.requiere_si_de.as_deref(), Some("Martín (finanzas)"));
        assert_eq!(a.asunto, "¿Aprobamos 5\u{a0}% a Café Altura?");
        assert!(a.cuerpo.starts_with("Hola, Martín."));
        assert!(a.cuerpo.contains("Martín Rey (Café Altura) pidió 8\u{a0}%"));
        assert!(a.cuerpo.contains("recomiendo ofrecerle 5\u{a0}%"));
        assert!(
            a.cuerpo
                .contains("Condición: Que pague la FAC-1019 esta semana.")
        );
        assert!(a.cuerpo.contains("- Razón uno\n- Razón dos"));
        assert!(a.cuerpo.ends_with("Sofía"));
        assert_eq!(a.fuentes, d.fuentes);
    }

    #[test]
    fn sin_condicion_el_pedido_no_la_inventa() {
        let d = DecisionDescuento {
            condicion: None,
            ..decision()
        };
        assert!(!pedido_a_finanzas(&d).cuerpo.contains("Condición"));
    }

    #[test]
    fn la_decision_del_comite_se_cita_con_su_minuto() {
        let d = Decision {
            id: "dec-precio-enero".to_string(),
            titulo: "Subir 6 % el precio del café desde enero".to_string(),
            fecha: Fecha::new(2026, 11, 16),
            origen: "Comité semanal".to_string(),
            minuto: Some(18),
            area: Area::Direccion,
        };
        let c = cita_decision(&d);
        assert_eq!(c.fuente, Fuente::Reunion);
        assert_eq!(c.ubicacion, "Comité semanal, 16 nov");
        assert_eq!(c.detalle, "minuto 18");
        let sin_minuto = Decision { minuto: None, ..d };
        assert_eq!(cita_decision(&sin_minuto).detalle, "");
    }

    #[test]
    fn solo_pasan_las_decisiones_sobre_precio() {
        let mk = |id: &str, titulo: &str| Decision {
            id: id.to_string(),
            titulo: titulo.to_string(),
            fecha: Fecha::new(2026, 11, 16),
            origen: "Comité semanal".to_string(),
            minuto: None,
            area: Area::Direccion,
        };
        let todas = vec![
            mk("a", "Subir 6 % el precio del café desde enero"),
            mk("b", "Contratar un conductor para las rutas del norte"),
            mk("c", "Revisar la Lista de PRECIOS"),
        ];
        let ids: Vec<String> = decisiones_de_precio(&todas)
            .into_iter()
            .map(|d| d.id)
            .collect();
        assert_eq!(ids, vec!["a", "c"]);
    }

    #[test]
    fn la_hoja_de_cartera_se_cita_con_su_fecha() {
        let doc = |actualizado: Option<Fecha>| Documento {
            id: "doc-hoja-de-cartera".to_string(),
            nombre: "Hoja de cartera".to_string(),
            ruta: "Drive > Finanzas".to_string(),
            estado: "Al día".to_string(),
            tono: Tono::Bien,
            actualizado,
            honguito: "Reishi".to_string(),
        };
        let hoy = cita_cartera(&[doc(Some(HOY))], HOY).expect("cita");
        assert_eq!(hoy.ubicacion, "Drive > Finanzas > Hoja de cartera");
        assert_eq!(hoy.detalle, "actualizada hoy");
        assert_eq!(hoy.fuente, Fuente::Drive);
        let antes = cita_cartera(&[doc(Some(Fecha::new(2026, 11, 2)))], HOY).expect("cita");
        assert_eq!(antes.detalle, "actualizada el 2 nov");
        assert_eq!(cita_cartera(&[doc(None)], HOY).expect("cita").detalle, "");
        assert!(cita_cartera(&[], HOY).is_none());
    }

    fn borrador(tipo: TipoAccion, id: &str) -> Accion {
        Accion {
            id: id.to_string(),
            tipo,
            agente: "Truffle".to_string(),
            para: "Martín Rey".to_string(),
            asunto: "Asunto".to_string(),
            cuerpo: "Cuerpo".to_string(),
            fuentes: Vec::new(),
            requiere_si_de: None,
        }
    }

    #[test]
    fn con_cartera_visible_el_pedido_se_arma_y_el_mensaje_es_el_de_truffle() {
        let d = DecisionDescuento {
            borrador: Some(borrador(TipoAccion::BorradorWhatsApp, "w1")),
            ..decision()
        };
        let (pedido, mensaje) = acciones_de(&d, true, SalidaCartera::PedirAqui, Nivel::Completo);
        assert_eq!(pedido.expect("pedido").id, "descuento-cafe-altura-finanzas");
        assert_eq!(mensaje.expect("mensaje").id, "w1");
    }

    #[test]
    fn el_atajo_del_telefono_repite_el_primer_paso_con_su_mismo_boton() {
        let pedido = Accion {
            requiere_si_de: Some("Martín Rey".to_string()),
            ..borrador(TipoAccion::PedirAprobacion, "p1")
        };
        let mensaje = borrador(TipoAccion::BorradorWhatsApp, "w1");

        // Con pedido y mensaje, el primer paso es el pedido a quien decide.
        let (accion, texto) = primer_paso(Some(&pedido), Some(&mensaje), true).expect("hay paso");
        assert_eq!(accion.id, "p1");
        assert_eq!(texto, "Ir al pedido a Martín Rey");
        // El nombre accesible del atajo no puede coincidir con el del botón de "Lo que sigue".
        assert_ne!(texto, texto_boton_pedido(&pedido));

        // Sin pedido (la cartera esta cerrada), el primer paso es el mensaje.
        let (accion, texto) = primer_paso(None, Some(&mensaje), true).expect("hay paso");
        assert_eq!(accion.id, "w1");
        assert_eq!(texto, "Ir al mensaje");
        assert_ne!(texto, TEXTO_BOTON_MENSAJE);

        assert!(primer_paso(None, None, true).is_none());
    }

    #[test]
    fn el_atajo_solo_aparece_con_la_cartera_visible() {
        let pedido = borrador(TipoAccion::PedirAprobacion, "p1");
        let mensaje = borrador(TipoAccion::BorradorWhatsApp, "w1");

        // Sin la cartera visible no hay recomendacion con su lista "Por qué": "Lo que sigue" queda
        // cerca y el mismo boton aparecia dos veces.
        assert!(primer_paso(Some(&pedido), Some(&mensaje), false).is_none());
        assert!(primer_paso(None, Some(&mensaje), false).is_none());

        // Con la cartera visible la recomendacion es larga y el paso queda lejos: se repite.
        assert!(primer_paso(Some(&pedido), Some(&mensaje), true).is_some());
    }

    #[test]
    fn el_texto_del_boton_del_pedido_nombra_a_quien_decide_o_cae_a_un_generico() {
        let mut pedido = borrador(TipoAccion::PedirAprobacion, "p1");
        pedido.requiere_si_de = Some("Martín".to_string());
        assert_eq!(texto_boton_pedido(&pedido), "Revisar el pedido a Martín");
        pedido.requiere_si_de = None;
        assert_eq!(
            texto_boton_pedido(&pedido),
            "Revisar el pedido a quien decide"
        );
    }

    #[test]
    fn si_el_motor_ya_pide_el_si_no_se_duplica() {
        let d = DecisionDescuento {
            borrador: Some(borrador(TipoAccion::PedirAprobacion, "p1")),
            ..decision()
        };
        let (pedido, mensaje) = acciones_de(&d, false, SalidaCartera::PedirAqui, Nivel::Completo);
        assert_eq!(pedido.expect("pedido").id, "p1");
        assert!(mensaje.is_none());
    }

    #[test]
    fn sin_descuento_que_recomendar_no_se_pide_nada_a_finanzas() {
        let d = DecisionDescuento {
            recomendado_pct: 0,
            borrador: None,
            ..decision()
        };
        assert_eq!(
            acciones_de(&d, true, SalidaCartera::PedirAqui, Nivel::Completo),
            (None, None)
        );
        let sin_cartera = DecisionDescuento {
            borrador: None,
            ..decision()
        };
        assert_eq!(
            acciones_de(
                &sin_cartera,
                false,
                SalidaCartera::PedirAqui,
                Nivel::Completo
            ),
            (None, None)
        );
    }

    #[test]
    fn lo_recomendado_dice_por_que_todavia_no_hay_porcentaje() {
        assert_eq!(
            recomendado_texto(5, true),
            ("5\u{a0}%".to_string(), Tono::Bien)
        );
        assert_eq!(
            recomendado_texto(0, true),
            ("Ninguno".to_string(), Tono::Riesgo)
        );
        assert_eq!(
            recomendado_texto(0, false),
            ("Aún no".to_string(), Tono::Atencion)
        );
    }

    #[test]
    fn el_foco_se_mueve_solo_cuando_el_atajo_pasa_de_pendiente_a_resuelto() {
        assert!(debe_mover_foco(true, false));
        assert!(!debe_mover_foco(true, true));
        assert!(!debe_mover_foco(false, false));
        assert!(!debe_mover_foco(false, true));
    }

    #[test]
    fn el_titulo_de_lo_que_sigue_puede_recibir_el_foco() {
        let fuente = include_str!("descuento.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        let titulo = sin_pruebas
            .lines()
            .find(|l| l.contains("id=ID_LO_QUE_SIGUE"))
            .unwrap_or_default();
        assert!(
            titulo.contains("tabindex=\"-1\""),
            "falta tabindex: {titulo}"
        );
        assert!(!ID_LO_QUE_SIGUE.contains(' '));
    }

    #[test]
    fn el_archivo_no_tiene_rayas_largas_ni_colores_fijos() {
        let fuente = include_str!("descuento.rs");
        assert!(!fuente.contains('\u{2014}'));
        for patron in [["rg", "b("], ["hs", "l("]] {
            assert!(!fuente.contains(&patron.concat()));
        }
    }

    fn cafe_altura() -> String {
        "cafe-altura".to_string()
    }

    fn decision_con(reglas: &[ReglaCompartir]) -> DecisionDescuento {
        evaluar_descuento(
            &memoria::corpus::andina(),
            &cafe_altura(),
            PEDIDO_PCT,
            HOY,
            reglas,
        )
        .expect("Café Altura existe")
    }

    #[test]
    fn el_pedido_de_la_cartera_solo_existe_con_la_cartera_cerrada() {
        let cerrada = reglas_propuestas();
        let d = decision_con(&cerrada);
        assert_eq!(
            pedido_de_cartera(&d, Nivel::Nunca, SalidaCartera::PedirAqui).as_deref(),
            Some("acc-pedir-cartera-cafe-altura")
        );
        let abierta = aprobar(&cerrada, "fin-ventas-cartera");
        let d = decision_con(&abierta);
        assert_eq!(
            pedido_de_cartera(&d, Nivel::Completo, SalidaCartera::PedirAqui),
            None
        );
        assert_eq!(
            pedido_de_cartera(&d, Nivel::SoloResumen, SalidaCartera::PedirAqui),
            None
        );
    }

    #[test]
    fn la_regla_de_cartera_se_encuentra_por_areas_y_dato() {
        let reglas = reglas_propuestas();
        let r = regla_de_cartera(&reglas).expect("existe");
        assert_eq!(r.id, "fin-ventas-cartera");
        assert_eq!(regla_de_cartera(&[]), None);
    }

    #[test]
    fn la_espera_arranca_al_mandar_y_se_limpia_si_se_recarga() {
        // (mandado, cartera visible, esperando, al abrir)
        assert_eq!(paso_espera(false, false, false, false), PasoEspera::Nada);
        assert_eq!(paso_espera(true, false, false, false), PasoEspera::Iniciar);
        assert_eq!(paso_espera(true, false, true, false), PasoEspera::Nada);
        assert_eq!(paso_espera(true, true, false, false), PasoEspera::Nada);
        assert_eq!(paso_espera(true, false, false, true), PasoEspera::Limpiar);
        assert_eq!(
            paso_espera(true, false, true, true),
            PasoEspera::Nada,
            "volver a la pantalla a mitad de la espera no la corta"
        );
        assert_eq!(paso_espera(false, false, false, true), PasoEspera::Nada);
    }

    #[test]
    fn pedido_mandado_sin_cartera_pasa_a_esperando_y_luego_a_cartera_aprobada_con_recomendacion() {
        let reglas = reglas_propuestas();
        let esperando: Vec<String> = Vec::new();
        let d = decision_con(&reglas);
        assert_eq!(d.recomendado_pct, 0, "sin cartera no hay número");
        let id = pedido_de_cartera(&d, Nivel::Nunca, salida_de_cartera(&reglas))
            .expect("pide la cartera");
        let aprobadas = vec![id.clone(), "otra".to_string()];

        // Se mandó el pedido: arranca la espera.
        assert_eq!(paso_espera(true, false, false, false), PasoEspera::Iniciar);
        let esperando = con_id(&esperando, &id);

        // Pasa la espera: Martín dijo que sí.
        let (r0, e0, a0) = (reglas.clone(), esperando.clone(), aprobadas.clone());
        let fin = terminar_espera(&reglas, &esperando, &aprobadas, &id).expect("se esperaba");
        assert_eq!(
            (reglas.clone(), esperando.clone(), aprobadas.clone()),
            (r0, e0, a0),
            "no muta"
        );
        let aprobada = fin
            .reglas
            .iter()
            .find(|r| r.id == "fin-ventas-cartera")
            .expect("regla");
        assert_eq!(aprobada.estado, EstadoRegla::Aprobada);
        assert!(fin.esperando.is_empty());
        assert_eq!(fin.aprobadas, vec!["otra".to_string()]);

        // Con la cartera abierta la recomendación aparece sola y ya no se pide la cartera.
        let nivel = nivel_para(&fin.reglas, Area::Finanzas, Area::Ventas, DATO_CARTERA);
        assert_ne!(nivel, Nivel::Nunca);
        let despues = decision_con(&fin.reglas);
        assert!(despues.recomendado_pct > 0, "ahora hay número");
        assert_eq!(
            pedido_de_cartera(&despues, nivel, salida_de_cartera(&fin.reglas)),
            None
        );
        assert_eq!(
            paso_espera(false, true, false, false),
            PasoEspera::Nada,
            "ya no hay nada que esperar"
        );
        let (pedido, _) = acciones_de(
            &despues,
            true,
            salida_de_cartera(&fin.reglas),
            Nivel::Completo,
        );
        assert_eq!(
            pedido.expect("pedido nuevo").id,
            "descuento-cafe-altura-finanzas"
        );
    }

    #[test]
    fn un_si_que_llega_tras_un_reinicio_no_aprueba_nada() {
        let reglas = reglas_propuestas();
        let aprobadas = vec!["acc-pedir-cartera-cafe-altura".to_string()];
        assert_eq!(
            terminar_espera(&reglas, &[], &aprobadas, "acc-pedir-cartera-cafe-altura"),
            None
        );
        assert_eq!(
            terminar_espera(
                &reglas,
                &["otro".to_string()],
                &aprobadas,
                "acc-pedir-cartera-cafe-altura"
            ),
            None
        );
    }

    #[test]
    fn si_la_cartera_ya_no_esta_propuesta_el_si_no_la_toca() {
        let rechazada = rechazar(&reglas_propuestas(), "fin-ventas-cartera");
        let id = "acc-pedir-cartera-cafe-altura".to_string();
        let fin = terminar_espera(
            &rechazada,
            std::slice::from_ref(&id),
            std::slice::from_ref(&id),
            &id,
        )
        .expect("se esperaba");
        assert_eq!(fin.reglas, rechazada, "una regla rechazada no se reabre");
        assert!(fin.esperando.is_empty() && fin.aprobadas.is_empty());
        let abierta = aprobar(&reglas_propuestas(), "fin-ventas-cartera");
        let fin = terminar_espera(
            &abierta,
            std::slice::from_ref(&id),
            std::slice::from_ref(&id),
            &id,
        )
        .expect("se esperaba");
        assert_eq!(fin.reglas, abierta, "ya aprobada por otro camino");
    }

    #[test]
    fn el_aviso_de_espera_nombra_a_martin_y_no_lleva_raya_larga() {
        assert_eq!(AVISO_ESPERA, "Martín (finanzas) está mirando tu pedido");
        assert!(!AVISO_ESPERA.contains('\u{2014}'));
    }

    fn regla_de_cartera_con(estado: EstadoRegla, nivel: Nivel) -> Vec<ReglaCompartir> {
        reglas_propuestas()
            .into_iter()
            .map(|r| {
                if r.id == "fin-ventas-cartera" {
                    ReglaCompartir { estado, nivel, ..r }
                } else {
                    r
                }
            })
            .collect()
    }

    #[test]
    fn la_salida_depende_de_la_regla_tal_como_esta() {
        use EstadoRegla::{Aprobada, Propuesta, Rechazada};
        let salida = |e, n| salida_de_cartera(&regla_de_cartera_con(e, n));
        assert_eq!(salida(Propuesta, Nivel::Completo), SalidaCartera::PedirAqui);
        assert_eq!(
            salida(Propuesta, Nivel::SoloResumen),
            SalidaCartera::PedirAqui
        );
        assert_eq!(salida(Propuesta, Nivel::Nunca), SalidaCartera::EnNunca);
        assert_eq!(salida(Rechazada, Nivel::Completo), SalidaCartera::Rechazada);
        assert_eq!(salida(Rechazada, Nivel::Nunca), SalidaCartera::Rechazada);
        assert_eq!(salida(Aprobada, Nivel::Nunca), SalidaCartera::EnNunca);
        assert_eq!(salida(Aprobada, Nivel::Completo), SalidaCartera::Otro);
        assert_eq!(salida_de_cartera(&[]), SalidaCartera::Otro);
        assert_eq!(
            salida_de_cartera(&reglas_propuestas()),
            SalidaCartera::PedirAqui,
            "el recorrido normal ofrece el pedido en sitio"
        );
    }

    #[test]
    fn con_la_regla_rechazada_o_en_nunca_no_se_ofrece_ningun_pedido() {
        use EstadoRegla::{Propuesta, Rechazada};
        for (estado, nivel) in [(Rechazada, Nivel::Completo), (Propuesta, Nivel::Nunca)] {
            let reglas = regla_de_cartera_con(estado, nivel);
            let d = decision_con(&reglas);
            let salida = salida_de_cartera(&reglas);
            assert!(
                d.borrador
                    .as_ref()
                    .is_some_and(|b| b.tipo == TipoAccion::PedirAprobacion),
                "el motor sigue pidiendo la cartera, la pantalla es la que no lo ofrece"
            );
            assert_eq!(pedido_de_cartera(&d, Nivel::Nunca, salida), None);
            assert_eq!(
                acciones_de(&d, false, salida, Nivel::Completo),
                (None, None)
            );
        }
    }

    #[test]
    fn el_pedido_en_sitio_pide_lo_mismo_que_aprueba_la_regla() {
        let reglas = reglas_propuestas();
        let d = decision_con(&reglas);
        let salida = salida_de_cartera(&reglas);
        assert_eq!(
            pedido_de_cartera(&d, Nivel::Nunca, salida).as_deref(),
            Some("acc-pedir-cartera-cafe-altura")
        );
        let original = d.borrador.clone().expect("borrador del motor");
        let (pedido, mensaje) = acciones_de(&d, false, salida, Nivel::Completo);
        let pedido = pedido.expect("se ofrece el pedido");
        assert!(mensaje.is_none());
        assert_eq!(
            pedido.asunto,
            "¿Compartimos la cartera por cliente con Ventas?"
        );
        assert!(!pedido.asunto.contains("al día"));
        assert!(pedido.cuerpo.contains("Café Altura"));
        assert!(pedido.cuerpo.contains("cartera por cliente"));
        assert!(!pedido.cuerpo.contains('\u{2014}'));
        // Lo demás sigue siendo del motor: mismo id, quien decide y fuentes.
        assert_eq!(pedido.id, original.id);
        assert_eq!(pedido.requiere_si_de, original.requiere_si_de);
        assert_eq!(pedido.fuentes, original.fuentes);
        assert_eq!(pedido.tipo, TipoAccion::PedirAprobacion);
        // La regla que se aprueba es esa misma cartera por cliente.
        let regla = regla_de_cartera(&reglas).expect("regla");
        assert!(
            pedido
                .asunto
                .to_lowercase()
                .contains(&regla.dato.to_lowercase())
        );
    }

    #[test]
    fn cada_salida_dice_su_motivo_y_deja_permisos_en_su_lugar() {
        let aqui = texto_de_bloqueo(SalidaCartera::PedirAqui);
        assert_eq!(
            aqui.ayuda,
            "Sin saber cuánto debe, no puedo recomendarte un descuento firme. Pide el sí de Martín aquí abajo y vuelvo con el número."
        );
        assert!(!aqui.permisos_primario, "no compite con el pedido en sitio");
        let rechazada = texto_de_bloqueo(SalidaCartera::Rechazada);
        assert_eq!(
            rechazada.estado,
            "Martín no comparte la cartera con Ventas."
        );
        assert!(rechazada.permisos_primario);
        let nunca = texto_de_bloqueo(SalidaCartera::EnNunca);
        assert_eq!(
            nunca.estado,
            "El nivel de la cartera está en Nunca. Cámbialo en Permisos."
        );
        assert!(nunca.permisos_primario);
        for salida in [
            SalidaCartera::Rechazada,
            SalidaCartera::EnNunca,
            SalidaCartera::Otro,
        ] {
            let t = texto_de_bloqueo(salida);
            assert!(
                !t.ayuda.contains("aquí abajo"),
                "no promete un pedido que no hay"
            );
            assert!(t.permisos_primario);
        }
        for salida in [
            SalidaCartera::PedirAqui,
            SalidaCartera::Rechazada,
            SalidaCartera::EnNunca,
            SalidaCartera::Otro,
        ] {
            let t = texto_de_bloqueo(salida);
            assert!(!t.estado.is_empty() && !t.ayuda.is_empty());
            assert!(!t.estado.contains('\u{2014}') && !t.ayuda.contains('\u{2014}'));
        }
    }

    #[test]
    fn al_llegar_el_si_la_linea_nombra_al_cliente_y_pide_mover_el_foco() {
        let reglas = reglas_propuestas();
        let d = decision_con(&reglas);
        let id = pedido_de_cartera(&d, Nivel::Nunca, salida_de_cartera(&reglas)).expect("pedido");
        let esperando = vec![id.clone()];
        let antes = nivel_para(&reglas, Area::Finanzas, Area::Ventas, DATO_CARTERA);
        let fin = terminar_espera(&reglas, &esperando, &esperando, &id).expect("se esperaba");
        let ahora = nivel_para(&fin.reglas, Area::Finanzas, Area::Ventas, DATO_CARTERA);
        assert_eq!(
            tras_cambio_de_nivel(antes, ahora, &d.cliente.nombre),
            TrasNivel::LlegoElSi(
                "Martín dijo que sí. Ya veo la cartera de Café Altura.".to_string()
            )
        );
    }

    #[test]
    fn la_linea_del_si_solo_sale_al_abrirse_la_cartera() {
        let n = |a, b| tras_cambio_de_nivel(a, b, "Café Altura");
        assert_eq!(n(Nivel::Nunca, Nivel::Nunca), TrasNivel::Nada);
        assert_eq!(n(Nivel::Completo, Nivel::SoloResumen), TrasNivel::Nada);
        assert_eq!(n(Nivel::Completo, Nivel::Completo), TrasNivel::Nada);
        assert_eq!(n(Nivel::Completo, Nivel::Nunca), TrasNivel::SeCerro);
        assert_eq!(n(Nivel::SoloResumen, Nivel::Nunca), TrasNivel::SeCerro);
        assert!(matches!(
            n(Nivel::Nunca, Nivel::Completo),
            TrasNivel::LlegoElSi(_)
        ));
        assert!(matches!(
            n(Nivel::Nunca, Nivel::SoloResumen),
            TrasNivel::LlegoElSi(_)
        ));
    }

    #[test]
    fn el_pedido_sin_cartera_tambien_se_vigila_para_mover_el_foco() {
        // Sin cartera no hay atajo (primer_paso es None), pero el pedido sigue en "Lo que sigue".
        let reglas = reglas_propuestas();
        let d = decision_con(&reglas);
        let (pedido, mensaje) = acciones_de(&d, false, salida_de_cartera(&reglas), Nivel::Completo);
        assert!(primer_paso(pedido.as_ref(), mensaje.as_ref(), false).is_none());
        assert_eq!(
            ids_vigilados(pedido.as_ref(), mensaje.as_ref()),
            vec!["acc-pedir-cartera-cafe-altura".to_string()]
        );
        let ambos = ids_vigilados(
            pedido.as_ref(),
            Some(&borrador(TipoAccion::BorradorWhatsApp, "w1")),
        );
        assert_eq!(ambos.len(), 2);
        assert!(ids_vigilados(None, None).is_empty());
    }

    #[test]
    fn el_foco_vuelve_a_lo_que_sigue_al_mandar_o_descartar_con_o_sin_cartera() {
        use Revision::{Aprobada, Descartada, Pendiente};
        // Mandar y descartar llevan el foco al mismo título, haya o no atajo.
        assert_eq!(
            foco_tras_revision(&[Pendiente], &[Aprobada]),
            Some(ID_LO_QUE_SIGUE)
        );
        assert_eq!(
            foco_tras_revision(&[Pendiente], &[Descartada]),
            Some(ID_LO_QUE_SIGUE)
        );
        assert_eq!(
            foco_tras_revision(&[Aprobada, Pendiente], &[Aprobada, Descartada]),
            Some(ID_LO_QUE_SIGUE)
        );
        // Sin cambio, el foco no se toca.
        assert_eq!(foco_tras_revision(&[Pendiente], &[Pendiente]), None);
        assert_eq!(foco_tras_revision(&[Aprobada], &[Aprobada]), None);
        assert_eq!(foco_tras_revision(&[], &[]), None);
    }

    #[test]
    fn al_deshacer_un_descarte_el_foco_vuelve_a_lo_que_sigue() {
        use Revision::{Aprobada, Descartada, Pendiente};
        // El botón Deshacer se desmonta al restituir el pedido: el foco no puede caer en BODY.
        assert_eq!(
            foco_tras_revision(&[Descartada], &[Pendiente]),
            Some(ID_LO_QUE_SIGUE)
        );
        assert_eq!(
            foco_tras_revision(&[Aprobada, Descartada], &[Aprobada, Pendiente]),
            Some(ID_LO_QUE_SIGUE)
        );
        // Una acción aprobada no se deshace: no hay evento que enfocar.
        assert_eq!(foco_tras_revision(&[Aprobada], &[Pendiente]), None);
    }

    #[test]
    fn la_espera_de_martin_no_compite_con_la_caja_de_la_bandeja() {
        // El aviso de espera y "Quedó en la Bandeja" salen a la vez al mandar sin cartera:
        // solo uno puede ser región viva. Mientras el pedido no sale (o se descartó), el aviso
        // de espera sí se anuncia.
        assert!(espera_sin_voz(Revision::Aprobada));
        assert!(!espera_sin_voz(Revision::Pendiente));
        assert!(!espera_sin_voz(Revision::Descartada));
    }

    #[test]
    fn solo_el_mensaje_corto_es_region_viva_y_no_las_tarjetas_de_los_pasos() {
        let fuente = include_str!("descuento.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        // Cada paso usa el componente compartido, que solo anuncia su mensaje corto.
        assert!(
            sin_pruebas.contains("<AccionRevisable"),
            "los pasos usan el componente compartido"
        );
        assert!(
            !sin_pruebas.contains("RevisionDelPaso"),
            "no queda una copia local del componente"
        );
        assert!(
            !sin_pruebas.contains("aria-live"),
            "usa role=status en el mensaje"
        );
        // Una sola región aquí: el aviso de arriba ("Martín dijo que sí"). La del mensaje del
        // paso vive en AccionRevisable (enfriandose.rs) y su prueba vigila que sea una sola.
        assert_eq!(sin_pruebas.matches("role=\"status\"").count(), 1);
    }

    #[test]
    fn el_foco_de_lo_que_sigue_no_depende_del_atajo() {
        let fuente = include_str!("descuento.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        let atajo = sin_pruebas
            .split("fn AtajoPaso")
            .nth(1)
            .and_then(|s| s.split("#[component]").next())
            .unwrap_or_default();
        assert!(!atajo.is_empty());
        assert!(
            !atajo.contains("enfocar_titulo"),
            "el atajo no se monta sin cartera: el foco no puede vivir ahí"
        );
        assert!(
            sin_pruebas.contains("<FocoLoQueSigue"),
            "el foco vive en un componente que siempre se monta con el bloque Lo que sigue"
        );
    }

    #[test]
    fn el_pedido_es_el_boton_principal_con_o_sin_cartera() {
        // El pedido resuelve la tarea: es primario aunque la cartera esté cerrada.
        assert!(paso_es_principal(true, true));
        assert!(paso_es_principal(true, false));
        // El mensaje solo es principal cuando no hay pedido antes.
        assert!(paso_es_principal(false, false));
        assert!(!paso_es_principal(false, true));
    }

    #[test]
    fn la_condicion_sigue_a_la_salida_de_la_cartera() {
        let motor =
            Some("Que Martín confirme en finanzas que Café Altura está al día.".to_string());
        let c = |visible, salida| condicion_visible(motor.clone(), visible, salida);
        assert_eq!(
            c(false, SalidaCartera::Rechazada).as_deref(),
            Some("Que Martín comparta la cartera con Ventas.")
        );
        assert_eq!(
            c(false, SalidaCartera::EnNunca).as_deref(),
            Some("Cambia el nivel de la cartera en Permisos.")
        );
        // Mientras se puede pedir el sí, o con la cartera abierta, queda la del motor.
        assert_eq!(c(false, SalidaCartera::PedirAqui), motor);
        assert_eq!(c(true, SalidaCartera::Otro), motor);
        // Sin condición no se inventa ninguna.
        assert_eq!(
            condicion_visible(None, false, SalidaCartera::Rechazada),
            None
        );
        for s in [SalidaCartera::Rechazada, SalidaCartera::EnNunca] {
            let t = c(false, s).unwrap_or_default();
            assert!(!t.contains("al día") && !t.contains('\u{2014}'));
        }
    }

    #[test]
    fn el_pedido_nombra_el_nivel_que_se_pide() {
        let reglas = reglas_propuestas();
        let d = decision_con(&reglas);
        let salida = salida_de_cartera(&reglas);
        let pide = |nivel| acciones_de(&d, false, salida, nivel).0.expect("pedido");
        let resumen = pide(Nivel::SoloResumen);
        assert_eq!(
            resumen.asunto,
            "¿Compartimos el resumen de la cartera con Ventas?"
        );
        assert!(resumen.cuerpo.contains("el resumen de la cartera"));
        assert!(!resumen.cuerpo.contains("cartera por cliente"));
        let completo = pide(Nivel::Completo);
        assert_eq!(
            completo.asunto,
            "¿Compartimos la cartera por cliente con Ventas?"
        );
        assert!(completo.cuerpo.contains("la cartera por cliente"));
        for a in [&resumen, &completo] {
            assert!(!a.cuerpo.contains('\u{2014}'));
            assert_eq!(a.id, "acc-pedir-cartera-cafe-altura");
        }
    }

    #[test]
    fn el_nivel_del_pedido_es_el_de_la_regla_propuesta() {
        let con = |n| nivel_del_pedido(&regla_de_cartera_con(EstadoRegla::Propuesta, n));
        assert_eq!(con(Nivel::SoloResumen), Nivel::SoloResumen);
        assert_eq!(con(Nivel::Completo), Nivel::Completo);
        assert_eq!(nivel_del_pedido(&reglas_propuestas()), Nivel::Completo);
        assert_eq!(nivel_del_pedido(&[]), Nivel::Completo);
    }
}

#[cfg(test)]
mod pruebas_a41 {
    #[test]
    fn cada_accion_revisable_de_descuento_deja_el_foco_a_lo_que_sigue() {
        let fuente = include_str!("descuento.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        let usos: Vec<&str> = sin_pruebas
            .split("<AccionRevisable")
            .skip(1)
            .map(|resto| resto.split("/>").next().unwrap_or_default())
            .collect();
        assert!(!usos.is_empty(), "descuento usa AccionRevisable");
        for uso in usos {
            assert!(
                uso.contains("foco_en_la_pagina=true"),
                "este uso no deja el foco a Lo que sigue: {uso}"
            );
        }
    }
}
