//! Caso de uso 3 (W5): /descuento, decidir si se le da el descuento que pide un cliente.
//!
//! Cruza la cartera (solo lo que Finanzas comparte con Ventas), la decisión del comité, la lista
//! de precios y el último mensaje del cliente. Muestra la recomendación con sus razones y pide
//! el sí de Martín (finanzas) por la Bandeja. Si la cartera no está compartida, la pantalla lo
//! dice y no muestra ningún monto. Todo color sale de las clases de main.css.

use std::time::Duration;

use leptos::{html, prelude::*};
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

/// Por qué Ventas no ve la cartera, según en qué va la regla de Finanzas a Ventas.
fn motivo_bloqueo(reglas: &[ReglaCompartir]) -> String {
    let estado = regla_de_cartera(reglas).map(|r| r.estado);
    match estado {
        Some(EstadoRegla::Propuesta) => {
            "Celia propuso compartirla, pero Finanzas todavía no dice que sí.".to_string()
        }
        Some(EstadoRegla::Rechazada) => "Finanzas decidió no compartirla con Ventas.".to_string(),
        _ => "Finanzas no la comparte con Ventas.".to_string(),
    }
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
) -> (Option<Accion>, Option<Accion>) {
    let armar_pedido = decision.recomendado_pct > 0 && cartera_visible;
    match decision.borrador.clone() {
        Some(b) if b.tipo == TipoAccion::PedirAprobacion => (Some(b), None),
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

/// El primer paso de "Lo que sigue" con el texto de su botón: el pedido de sí si hay, si no el
/// mensaje. En teléfono ese botón se repite bajo la recomendación, porque "Lo que sigue" queda
/// muy abajo.
fn primer_paso(pedido: Option<&Accion>, mensaje: Option<&Accion>) -> Option<(Accion, String)> {
    match (pedido, mensaje) {
        (Some(p), _) => Some((p.clone(), texto_boton_pedido(p))),
        (None, Some(m)) => Some((m.clone(), TEXTO_BOTON_MENSAJE.to_string())),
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
fn pedido_de_cartera(decision: &DecisionDescuento, nivel: Nivel) -> Option<String> {
    if nivel != Nivel::Nunca {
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
    view! {
        <Title text="Decidir un descuento · Mycelium" />
        <Encabezado
            etiqueta="Decidir un descuento".to_string()
            titulo=format!("¿Puedo darle {pct} a {}?", cliente.nombre)
            bajada=bajada
        />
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
    let id_pedido_cartera = pedido_de_cartera(&decision, nivel);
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
    let (pedido, mensaje) = acciones_de(&decision, visible);
    let pedido = pedido.map(|a| legible(estado, a));
    let hay_pedido = pedido.is_some();
    let atajo = primer_paso(pedido.as_ref(), mensaje.as_ref());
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
                principal=visible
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
                principal=visible && !hay_pedido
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
                <Veredicto decision=decision.clone() cartera_visible=visible />
                {atajo.map(|(accion, texto)| view! { <AtajoPaso accion=accion texto=texto /> })}
                {hay_pasos
                    .then(|| {
                        view! {
                            <section class="tarjeta subir" aria-labelledby=ID_LO_QUE_SIGUE>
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
fn Veredicto(decision: DecisionDescuento, cartera_visible: bool) -> impl IntoView {
    let condicion = decision.condicion.map(|c| {
        view! {
            <div class="tarjeta-plana pila">
                <span class="etiqueta">"Condición"</span>
                <p class="texto">{c}</p>
            </div>
        }
    });
    let (texto_recomendado, tono_recomendado) =
        recomendado_texto(decision.recomendado_pct, cartera_visible);
    view! {
        <section class="tarjeta subir" aria-labelledby="veredicto-titulo">
            <span class="etiqueta">"Lo que recomienda tu cerebro"</span>
            <h2 class="titulo-l" id="veredicto-titulo">
                {decision.veredicto}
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

/// Id del título de "Lo que sigue": a donde va el foco cuando el atajo del teléfono se resuelve.
const ID_LO_QUE_SIGUE: &str = "lo-que-sigue-titulo";

/// ¿El atajo acaba de resolverse? Solo al pasar de pendiente a resuelto el foco se mueve.
fn debe_mover_foco(antes_pendiente: bool, ahora_pendiente: bool) -> bool {
    antes_pendiente && !ahora_pendiente
}

/// Lleva el foco al título de "Lo que sigue" y lo trae a la vista, cuando la vista ya se pintó.
/// Solo si el atajo se ve (teléfono): en computadora el atajo está oculto y no se toca el foco.
fn enfocar_lo_que_sigue(atajo: NodeRef<html::Div>) {
    set_timeout(
        move || {
            let visible = atajo
                .try_get_untracked()
                .flatten()
                .is_some_and(|el| el.offset_parent().is_some());
            if !visible {
                return;
            }
            let Some(titulo) = document()
                .get_element_by_id(ID_LO_QUE_SIGUE)
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                return;
            };
            let _ = titulo.focus();
            titulo.scroll_into_view();
        },
        Duration::ZERO,
    );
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
    let atajo = NodeRef::<html::Div>::new();
    // Al aprobar o descartar, el botón desaparece: el foco pasa al título de "Lo que sigue".
    Effect::new(move |previo: Option<bool>| {
        let ahora = pendiente.get();
        if debe_mover_foco(previo.unwrap_or(ahora), ahora) {
            enfocar_lo_que_sigue(atajo);
        }
        ahora
    });
    view! {
        <div class="solo-telefono" node_ref=atajo>
            {move || {
                pendiente
                    .get()
                    .then(|| view! { <AccionRevisable accion=accion.clone() texto=texto.clone() /> })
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
            <span class="fila-titulo">{titulo}</span>
            <span class="fila-sub">{detalle}</span>
            <AccionRevisable accion=accion texto=boton principal=principal />
        </div>
    }
}

/// Finanzas no comparte la cartera: se dice por qué y cómo seguir, sin ningún monto.
#[component]
fn CarteraBloqueada(nombre: String, pedido_id: Option<String>) -> impl IntoView {
    let estado = EstadoApp::usar();
    let motivo = move || estado.reglas.with(|r| motivo_bloqueo(r));
    // Mientras Martín mira el pedido no hay nada que hacer en Permisos: solo se espera.
    let esperando = move || {
        pedido_id
            .as_ref()
            .is_some_and(|id| estado.esperando_si.with(|e| e.iter().any(|x| x == id)))
    };
    view! {
        <Tarjeta titulo=format!("Todavía no veo la cartera de {nombre}")>
            {move || {
                if esperando() {
                    return view! { <Pensando texto=AVISO_ESPERA.to_string() /> }.into_any();
                }
                view! {
                    <Estado texto=motivo() tono=Tono::Atencion />
                    <p class="texto-2">
                        "Sin saber cuánto debe, no puedo recomendarte un descuento firme. Pide el sí de Martín en Permisos y vuelvo con el número."
                    </p>
                    <div class="fila-h">
                        <A href="/permisos?desde=descuento" attr:class="boton boton-primario">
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
                    <p class="texto">{d.titulo}</p>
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
        let pendiente = [regla(EstadoRegla::Propuesta, Nivel::Completo)];
        assert_eq!(
            motivo_bloqueo(&pendiente),
            "Celia propuso compartirla, pero Finanzas todavía no dice que sí."
        );
        let rechazada = [regla(EstadoRegla::Rechazada, Nivel::Completo)];
        assert_eq!(
            motivo_bloqueo(&rechazada),
            "Finanzas decidió no compartirla con Ventas."
        );
        let nunca = [regla(EstadoRegla::Aprobada, Nivel::Nunca)];
        assert_eq!(
            motivo_bloqueo(&nunca),
            "Finanzas no la comparte con Ventas."
        );
        assert_eq!(motivo_bloqueo(&[]), "Finanzas no la comparte con Ventas.");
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
        let (pedido, mensaje) = acciones_de(&d, true);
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
        let (accion, texto) = primer_paso(Some(&pedido), Some(&mensaje)).expect("hay paso");
        assert_eq!(accion.id, "p1");
        assert_eq!(texto, "Revisar el pedido a Martín Rey");

        // Sin pedido (la cartera esta cerrada), el primer paso es el mensaje.
        let (accion, texto) = primer_paso(None, Some(&mensaje)).expect("hay paso");
        assert_eq!(accion.id, "w1");
        assert_eq!(texto, "Revisar el mensaje");

        assert!(primer_paso(None, None).is_none());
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
        let (pedido, mensaje) = acciones_de(&d, false);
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
        assert_eq!(acciones_de(&d, true), (None, None));
        let sin_cartera = DecisionDescuento {
            borrador: None,
            ..decision()
        };
        assert_eq!(acciones_de(&sin_cartera, false), (None, None));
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
            pedido_de_cartera(&d, Nivel::Nunca).as_deref(),
            Some("acc-pedir-cartera-cafe-altura")
        );
        let abierta = aprobar(&cerrada, "fin-ventas-cartera");
        let d = decision_con(&abierta);
        assert_eq!(pedido_de_cartera(&d, Nivel::Completo), None);
        assert_eq!(pedido_de_cartera(&d, Nivel::SoloResumen), None);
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
        let id = pedido_de_cartera(&d, Nivel::Nunca).expect("pide la cartera");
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
        assert_eq!(pedido_de_cartera(&despues, nivel), None);
        assert_eq!(
            paso_espera(false, true, false, false),
            PasoEspera::Nada,
            "ya no hay nada que esperar"
        );
        let (pedido, _) = acciones_de(&despues, true);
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
}
