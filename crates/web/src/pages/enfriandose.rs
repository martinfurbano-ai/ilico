//! Casos de uso diarios de ventas (W5), primera pantalla: /enfriandose.
//!
//! "¿Qué clientes no han respondido?": los que se enfrían, con su borrador de reactivación.
//! Este archivo también guarda las piezas que comparten las tres pantallas de W5 (formato de
//! pesos y días, estado de aprobación y el botón que abre el panel de aprobación).
//! Nada sale sin tu sí: aquí solo se dejan borradores. Todo color sale de las clases de main.css.

use std::time::Duration;

use leptos::{html, prelude::*};
use leptos_meta::Title;
use leptos_router::components::A;
use memoria::fecha::HOY;
use memoria::model::{Accion, Area, ClienteFrio, Persona, TipoAccion, Tono};
use memoria::motor::clientes_enfriandose;
use wasm_bindgen::JsCast;

use crate::components::{
    AppShell, Avatar, Boton, Cifra, DeDondeSalio, Encabezado, Estado, PanelAprobacion, Pensando,
    TamanoAvatar, Tarjeta, Variante,
};
use crate::estado::EstadoApp;

const DIAS_UNA_SEMANA: i64 = 7;
const DIAS_DOS_SEMANAS: i64 = 14;
const DIAS_RIESGO: i64 = 21;
const UMBRALES: [(i64, &str); 2] = [
    (DIAS_UNA_SEMANA, "1 semana"),
    (DIAS_DOS_SEMANAS, "2 semanas"),
];
/// Pausa corta para que se vea al honguito trabajando antes de mostrar el resultado.
const PAUSA_PENSANDO_MS: u64 = 600;
/// Alto táctil mínimo de los controles que no son .boton.
const ALTO_TACTIL: &str = "min-height: 46px";
const LINEAS_BORRADOR: &str = "display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; white-space: pre-line";

// ---------------------------------------------------------------------------
// Lógica pura compartida (con pruebas nativas)
// ---------------------------------------------------------------------------

/// Pesos colombianos con punto de miles: 18400000 pasa a "$18.400.000".
pub(super) fn pesos(monto: u64) -> String {
    let digitos = monto.to_string();
    let total = digitos.len();
    let mut agrupado = String::with_capacity(total + total / 3);
    for (i, digito) in digitos.chars().enumerate() {
        if i > 0 && (total - i).is_multiple_of(3) {
            agrupado.push('.');
        }
        agrupado.push(digito);
    }
    format!("${agrupado}")
}

/// "1 día", "13 días".
pub(super) fn dias_texto(dias: i64) -> String {
    if dias == 1 {
        return "1 día".to_string();
    }
    format!("{dias} días")
}

/// Cuándo pasó algo, dado cuántos días atrás fue (negativo si es futuro).
pub(super) fn cuando(dias_atras: i64) -> String {
    match dias_atras {
        0 => "hoy".to_string(),
        1 => "ayer".to_string(),
        -1 => "mañana".to_string(),
        n if n > 0 => format!("hace {}", dias_texto(n)),
        n => format!("en {}", dias_texto(-n)),
    }
}

/// "8 %", con espacio duro, como en el resto del producto (vive en memoria, junto al motor).
pub(super) use memoria::formato::pct_texto;

/// 7 se dice "1 semana", 14 "2 semanas"; lo que no es múltiplo de 7 queda en días.
fn texto_umbral(dias: i64) -> String {
    if dias > 0 && dias % 7 == 0 {
        let semanas = dias / 7;
        return format!(
            "{semanas} {}",
            if semanas == 1 { "semana" } else { "semanas" }
        );
    }
    dias_texto(dias)
}

/// Resumen de una línea para el teléfono: "3 en silencio · $24.500.000 en juego".
/// Sin valor en juego (cero) queda solo la cantidad.
fn resumen_compacto(cantidad: usize, en_juego: u64) -> String {
    let base = format!("{cantidad} en silencio");
    if en_juego == 0 {
        return base;
    }
    format!("{base} · {} en juego", pesos(en_juego))
}

fn resumen_frios(cantidad: usize, dias: i64) -> String {
    let periodo = texto_umbral(dias);
    match cantidad {
        0 => format!("Nadie lleva {periodo} o más sin responder."),
        1 => format!("1 cliente lleva {periodo} o más sin responder."),
        n => format!("{n} clientes llevan {periodo} o más sin responder."),
    }
}

fn tono_por_silencio(dias: i64) -> Tono {
    if dias >= DIAS_RIESGO {
        return Tono::Riesgo;
    }
    if dias >= DIAS_DOS_SEMANAS {
        return Tono::Atencion;
    }
    Tono::Neutro
}

/// Clase de texto de main.css para un tono (el color lo pone la variable del tema).
pub(super) fn clase_tono(tono: Tono) -> &'static str {
    match tono {
        Tono::Bien => "texto-bien",
        Tono::Atencion => "texto-atencion",
        Tono::Riesgo => "texto-riesgo",
        Tono::Neutro => "texto",
    }
}

/// Qué pasó con una acción que Sofía revisó.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Revision {
    Pendiente,
    Aprobada,
    Descartada,
}

pub(super) fn revision_de(aprobadas: &[String], descartadas: &[String], id: &str) -> Revision {
    if aprobadas.iter().any(|a| a == id) {
        return Revision::Aprobada;
    }
    if descartadas.iter().any(|d| d == id) {
        return Revision::Descartada;
    }
    Revision::Pendiente
}

/// La lista con el id agregado (sin repetirlo). La original no cambia.
pub(super) fn con_id(lista: &[String], id: &str) -> Vec<String> {
    if lista.iter().any(|x| x == id) {
        return lista.to_vec();
    }
    lista.iter().cloned().chain([id.to_string()]).collect()
}

/// La lista sin ese id. La original no cambia.
pub(super) fn sin_id(lista: &[String], id: &str) -> Vec<String> {
    lista.iter().filter(|x| x.as_str() != id).cloned().collect()
}

pub(super) fn canal_texto(tipo: TipoAccion) -> &'static str {
    match tipo {
        TipoAccion::BorradorCorreo => "Gmail",
        TipoAccion::BorradorWhatsApp => "WhatsApp",
        TipoAccion::PedirAprobacion => "la Bandeja",
        TipoAccion::AgendarLlamada => "Calendar",
    }
}

/// Lo que se le dice a Sofía cuando aprueba: siempre deja claro que el envío es suyo.
pub(super) fn texto_resultado(accion: &Accion) -> String {
    match accion.tipo {
        TipoAccion::BorradorCorreo => "Quedó en tus borradores de Gmail. Tú lo envías.".to_string(),
        TipoAccion::BorradorWhatsApp => "Quedó listo en WhatsApp. Tú lo envías.".to_string(),
        TipoAccion::PedirAprobacion => format!(
            "Quedó en la Bandeja de {}. Espera su sí.",
            accion.requiere_si_de.as_deref().unwrap_or("quien decide")
        ),
        TipoAccion::AgendarLlamada => "La llamada quedó en tu Calendar.".to_string(),
    }
}

/// El motor identifica a quien decide por su id ("martin"); la pantalla lo muestra por su nombre.
pub(super) fn con_nombre_de_persona(accion: Accion, personas: &[Persona]) -> Accion {
    let requiere_si_de = accion.requiere_si_de.as_ref().map(|id| {
        personas
            .iter()
            .find(|p| &p.id == id)
            .map(etiqueta_persona)
            .unwrap_or_else(|| id.clone())
    });
    Accion {
        requiere_si_de,
        ..accion
    }
}

fn etiqueta_persona(persona: &Persona) -> String {
    if persona.area == Area::Finanzas {
        return format!("{} (finanzas)", persona.nombre);
    }
    persona.nombre.clone()
}

// ---------------------------------------------------------------------------
// Piezas compartidas con visita.rs y descuento.rs
// ---------------------------------------------------------------------------

/// Marca una acción como aprobada y la saca de las descartadas.
pub(super) fn aprobar_accion(estado: EstadoApp, id: &str) {
    estado.acciones_descartadas.update(|v| *v = sin_id(v, id));
    estado.acciones_aprobadas.update(|v| *v = con_id(v, id));
}

pub(super) fn descartar_accion(estado: EstadoApp, id: &str) {
    estado.acciones_descartadas.update(|v| *v = con_id(v, id));
}

pub(super) fn deshacer_descarte(estado: EstadoApp, id: &str) {
    estado.acciones_descartadas.update(|v| *v = sin_id(v, id));
}

/// La acción con el nombre de quien decide en lugar de su id.
pub(super) fn legible(estado: EstadoApp, accion: Accion) -> Accion {
    estado
        .corpus
        .with_value(|c| con_nombre_de_persona(accion, &c.personas))
}

/// Se vuelve true tras una pausa corta: el tiempo justo para ver al honguito pensando.
pub(super) fn usar_listo() -> ReadSignal<bool> {
    let (listo, poner_listo) = signal(false);
    set_timeout(
        move || {
            let _ = poner_listo.try_set(true);
        },
        Duration::from_millis(PAUSA_PENSANDO_MS),
    );
    listo
}

/// Lo que se lee tras descartar una acción (el mensaje corto que se anuncia).
pub(super) const MENSAJE_DESCARTADO: &str = "Lo descartaste. No salió nada.";

/// El mensaje corto de una acción ya resuelta. En reposo no hay texto que anunciar.
pub(super) fn mensaje_del_paso(revision: Revision, resultado: &str) -> Option<(String, Tono)> {
    match revision {
        Revision::Pendiente => None,
        Revision::Aprobada => Some((resultado.to_string(), Tono::Bien)),
        Revision::Descartada => Some((MENSAJE_DESCARTADO.to_string(), Tono::Neutro)),
    }
}

/// A dónde va el foco cuando una acción cambia de estado dentro de su propia fila.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DestinoFoco {
    Ninguno,
    /// El primer botón de la fila: "Deshacer" tras descartar, o el de abrir tras deshacer.
    BotonDeLaFila,
    /// El mensaje corto de la fila (role=status), cuando ya no queda ningún botón.
    MensajeDeLaFila,
}

/// Cada cambio de estado hace desaparecer el control que tenía el foco, y el foco cae a BODY:
/// al descartar el botón de abrir se desmonta y el panel no tiene a dónde devolverlo, así que va a
/// "Deshacer"; al aprobar no queda botón, así que va al mensaje de lo que pasó; al deshacer vuelve
/// al botón restituido. Si la página maneja su propio foco (`foco_en_la_pagina`) la fila no lo
/// mueve.
pub(super) fn foco_al_cambiar_revision(
    antes: Revision,
    ahora: Revision,
    foco_en_la_pagina: bool,
) -> DestinoFoco {
    if foco_en_la_pagina {
        return DestinoFoco::Ninguno;
    }
    match (antes, ahora) {
        (Revision::Descartada, Revision::Pendiente)
        | (Revision::Pendiente, Revision::Descartada) => DestinoFoco::BotonDeLaFila,
        (Revision::Pendiente, Revision::Aprobada) => DestinoFoco::MensajeDeLaFila,
        _ => DestinoFoco::Ninguno,
    }
}

/// Espera antes de enfocar dentro de la fila: que la fila ya se haya repintado y que el panel haya
/// terminado de cerrarse (al cerrar intenta devolver el foco a un botón que ya no está). En
/// /descuento la fila no mueve el foco (`foco_en_la_pagina`), así que no compite con "Lo que sigue".
const ESPERA_FOCO_BOTON: Duration = Duration::from_millis(10);

/// Qué se enfoca dentro de la fila: el primer botón o el mensaje corto.
fn selector_del_destino(destino: DestinoFoco) -> Option<&'static str> {
    match destino {
        DestinoFoco::Ninguno => None,
        DestinoFoco::BotonDeLaFila => Some("button"),
        DestinoFoco::MensajeDeLaFila => Some("[role=status]"),
    }
}

/// Enfoca el destino dentro de la fila cuando la fila ya se repintó. Si la fila ya no existe
/// (por ejemplo cambió la ruta antes de los 10 ms), no hace nada y no entra en pánico.
fn enfocar_en_la_fila(fila: NodeRef<html::Div>, destino: DestinoFoco) {
    let Some(selector) = selector_del_destino(destino) else {
        return;
    };
    set_timeout(
        move || {
            let elemento = fila
                .try_get_untracked()
                .flatten()
                .and_then(|f| f.query_selector(selector).ok().flatten())
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
            if let Some(elemento) = elemento {
                let _ = elemento.focus();
            }
        },
        ESPERA_FOCO_BOTON,
    );
}

/// Botón que abre el panel de aprobación de una acción. Después de aprobar muestra qué pasó
/// (y que el envío es de Sofía); después de descartar permite deshacer. Solo el mensaje corto es
/// región viva (montada desde el principio para que se anuncie y vacía en reposo): los botones y
/// las tarjetas no se anuncian.
/// "principal" marca la acción principal de la pantalla (solo una por pantalla).
#[component]
pub(super) fn AccionRevisable(
    accion: Accion,
    #[prop(into)] texto: String,
    #[prop(optional)] principal: bool,
    /// La página mueve el foco por su cuenta (por ejemplo /descuento a "Lo que sigue").
    #[prop(optional)]
    foco_en_la_pagina: bool,
) -> impl IntoView {
    let estado = EstadoApp::usar();
    let abierto = RwSignal::new(false);
    let id = accion.id.clone();
    let revision = Memo::new(move |_| {
        revision_de(
            &estado.acciones_aprobadas.get(),
            &estado.acciones_descartadas.get(),
            &id,
        )
    });
    let resultado = texto_resultado(&accion);
    let mensaje = Memo::new(move |_| mensaje_del_paso(revision.get(), &resultado));
    let variante = if principal {
        Variante::Primario
    } else {
        Variante::Secundario
    };
    let abrir = Callback::new(move |()| abierto.set(true));
    let al_cerrar = Callback::new(move |()| abierto.set(false));
    let al_aprobar = Callback::new(move |id: String| {
        aprobar_accion(estado, &id);
        abierto.set(false);
    });
    let al_descartar = Callback::new(move |id: String| {
        descartar_accion(estado, &id);
        abierto.set(false);
    });
    let id_deshacer = accion.id.clone();
    let deshacer = Callback::new(move |()| deshacer_descarte(estado, &id_deshacer));
    let fila = NodeRef::<html::Div>::new();
    Effect::new(move |antes: Option<Revision>| {
        let ahora = revision.get();
        if let Some(antes) = antes {
            enfocar_en_la_fila(
                fila,
                foco_al_cambiar_revision(antes, ahora, foco_en_la_pagina),
            );
        }
        ahora
    });

    view! {
        <div class="fila-h" node_ref=fila>
            // El mensaje va primero cuando existe; vacío sale del flujo y no deja hueco en la fila.
            <span
                role="status"
                tabindex="-1"
                style=move || {
                    if mensaje.with(Option::is_some) { "order: -1" } else { "position: absolute" }
                }
            >
                {move || {
                    mensaje.get().map(|(t, tono)| view! { <Estado texto=t tono=tono /> })
                }}
            </span>
            {move || match revision.get() {
                Revision::Pendiente => {
                    let accion = accion.clone();
                    view! {
                        <Boton texto=texto.clone() variante=variante al_hacer_clic=abrir />
                        {move || {
                            abierto
                                .get()
                                .then(|| {
                                    view! {
                                        <PanelAprobacion
                                            accion=accion.clone()
                                            al_aprobar=al_aprobar
                                            al_descartar=al_descartar
                                            al_cerrar=al_cerrar
                                        />
                                    }
                                })
                        }}
                    }
                        .into_any()
                }
                Revision::Aprobada => ().into_any(),
                Revision::Descartada => {
                    view! {
                        <Boton
                            texto="Deshacer".to_string()
                            variante=Variante::Fantasma
                            al_hacer_clic=deshacer
                        />
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

// ---------------------------------------------------------------------------
// Pantalla
// ---------------------------------------------------------------------------

#[component]
pub fn Enfriandose() -> impl IntoView {
    let estado = EstadoApp::usar();
    let umbral = RwSignal::new(DIAS_DOS_SEMANAS);
    let listo = usar_listo();
    let lista = Memo::new(move |_| {
        estado.corpus.with_value(|c| {
            estado
                .reglas
                .with(|r| clientes_enfriandose(c, HOY, umbral.get(), r))
        })
    });

    let selector = UMBRALES
        .iter()
        .map(|(dias, etiqueta)| {
            view! {
                <button
                    type="button"
                    style=ALTO_TACTIL
                    aria-pressed=move || (umbral.get() == *dias).to_string()
                    on:click=move |_| umbral.set(*dias)
                >
                    {*etiqueta}
                </button>
            }
        })
        .collect_view();

    view! {
        <AppShell>
            <Title text="Clientes que se enfrían · Mycelium" />
            <Encabezado
                etiqueta="Clientes que se enfrían".to_string()
                titulo="¿Qué clientes no han respondido?".to_string()
                bajada="Les escribimos nosotros y no contestaron. Truffle dejó un borrador para cada uno. Nada sale sin tu sí."
                    .to_string()
            />
            <div class="fila-h">
                <span class="texto-2" id="umbral-titulo">
                    "Sin respuesta desde hace"
                </span>
                <div class="segmentos" role="group" aria-labelledby="umbral-titulo">
                    {selector}
                </div>
            </div>
            <Show
                when=move || listo.get()
                fallback=|| {
                    view! {
                        <Pensando texto="Truffle está buscando a quién le escribiste y no te contestó".to_string() />
                    }
                }
            >
                <p class="texto-2" role="status">
                    {move || resumen_frios(lista.get().len(), umbral.get())}
                </p>
                {move || {
                    let frios = lista.get();
                    if frios.is_empty() {
                        return view! { <SinClientesFrios umbral=umbral /> }.into_any();
                    }
                    let en_juego: u64 = frios.iter().map(|f| f.cliente.valor).sum();
                    let compacto = resumen_compacto(frios.len(), en_juego);
                    view! {
                        <p class="texto resumen-compacto">{compacto}</p>
                        <div class="rejilla cifras-frios">
                            <Cifra
                                valor=frios.len().to_string()
                                etiqueta="Clientes en silencio".to_string()
                                nota="Les escribimos y no contestaron".to_string()
                                tono=Tono::Atencion
                            />
                            {(en_juego > 0)
                                .then(|| {
                                    view! {
                                        <Cifra
                                            valor=pesos(en_juego)
                                            etiqueta="Valor en juego".to_string()
                                            nota="Suma del valor de estas cuentas".to_string()
                                        />
                                    }
                                })}
                        </div>
                        <div class="pila">
                            {frios
                                .into_iter()
                                .map(|f| view! { <TarjetaFrio frio=f /> })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }}
            </Show>
        </AppShell>
    }
}

/// Estado vacío: nadie pasa el umbral elegido.
#[component]
fn SinClientesFrios(umbral: RwSignal<i64>) -> impl IntoView {
    let ver_una_semana = Callback::new(move |()| umbral.set(DIAS_UNA_SEMANA));
    view! {
        <Tarjeta titulo="Nadie se está enfriando".to_string()>
            <p class="texto-2">
                "Ningún cliente que te debía respuesta pasa de ese plazo. Cuando alguien lo pase, Truffle te deja un borrador aquí."
            </p>
            {move || {
                (umbral.get() > DIAS_UNA_SEMANA)
                    .then(|| {
                        view! {
                            <div class="fila-h">
                                <Boton
                                    texto="Ver con 1 semana".to_string()
                                    variante=Variante::Primario
                                    al_hacer_clic=ver_una_semana
                                />
                            </div>
                        }
                    })
            }}
        </Tarjeta>
    }
}

/// Un cliente que se enfría: señal, por qué importa, siguiente paso y el borrador de Truffle.
#[component]
fn TarjetaFrio(frio: ClienteFrio) -> impl IntoView {
    let estado = EstadoApp::usar();
    let tono = tono_por_silencio(frio.dias_silencio);
    let cliente = frio.cliente;
    let contacto = format!(
        "{}, {} · {}",
        cliente.contacto, cliente.contacto_rol, cliente.ciudad
    );
    let ruta_visita = format!("/visita/{}", cliente.id);
    let borrador = legible(estado, frio.borrador);
    let aviso = format!(
        "{} dejó un borrador para {} en {}",
        borrador.agente,
        sin_correo(&borrador.para),
        canal_texto(borrador.tipo)
    );
    let vista_previa = borrador.cuerpo.clone();
    let fuentes = borrador.fuentes.clone();
    let boton = format!(
        "Revisar el borrador para {}",
        primer_nombre(&cliente.contacto)
    );

    view! {
        <Tarjeta>
            <div class="fila-h">
                <Avatar nombre=cliente.nombre.clone() agente=false tamano=TamanoAvatar::Grande />
                <div class="fila-cuerpo" style="flex: 1 1 200px">
                    <h2 class="titulo-m">{cliente.nombre.clone()}</h2>
                    <span class="texto-3">{contacto}</span>
                </div>
                <div class="pila cifra-silencio" style="gap: 2px; align-items: flex-end">
                    <span class=format!("cifra {}", clase_tono(tono))>{frio.dias_silencio}</span>
                    <span class="texto-3">"días sin respuesta"</span>
                </div>
            </div>
            <div class="pila">
                <div>
                    <span class="etiqueta">"Última señal"</span>
                    <p class="texto">{frio.ultima_senal}</p>
                </div>
                <div>
                    <span class="etiqueta">"Por qué importa"</span>
                    <p class="texto">{frio.por_que_importa}</p>
                </div>
                <div>
                    <span class="etiqueta">"Siguiente paso"</span>
                    <p class="texto">{frio.siguiente_paso}</p>
                </div>
            </div>
            <div class="tarjeta-plana pila">
                <span class="texto-3">{aviso}</span>
                <p class="texto" style=LINEAS_BORRADOR>
                    {vista_previa}
                </p>
            </div>
            <div class="fila-h">
                <AccionRevisable accion=borrador texto=boton principal=true />
                <A href=ruta_visita attr:class="boton boton-secundario">
                    "Preparar la visita"
                </A>
            </div>
            <DeDondeSalio citas=fuentes />
        </Tarjeta>
    }
}

/// Primera palabra de un nombre ("Elena Prada" pasa a "Elena").
/// Deja solo el nombre de quien recibe: quita el correo entre `<` y `>`.
pub(super) fn sin_correo(para: &str) -> String {
    let nombre = para.split('<').next().unwrap_or(para);
    nombre.trim().to_string()
}

pub(super) fn primer_nombre(nombre: &str) -> String {
    nombre
        .split_whitespace()
        .next()
        .unwrap_or(nombre)
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_string()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use memoria::model::Area;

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

    fn lista(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|i| i.to_string()).collect()
    }

    #[test]
    fn pesos_agrupa_miles_con_punto() {
        assert_eq!(pesos(0), "$0");
        assert_eq!(pesos(950), "$950");
        assert_eq!(pesos(1_000), "$1.000");
        assert_eq!(pesos(46_000), "$46.000");
        assert_eq!(pesos(7_900_000), "$7.900.000");
        assert_eq!(pesos(18_400_000), "$18.400.000");
        assert_eq!(pesos(24_000_000), "$24.000.000");
    }

    #[test]
    fn dias_en_singular_y_plural() {
        assert_eq!(dias_texto(1), "1 día");
        assert_eq!(dias_texto(13), "13 días");
        assert_eq!(dias_texto(0), "0 días");
    }

    #[test]
    fn cuando_habla_de_pasado_y_futuro() {
        assert_eq!(cuando(0), "hoy");
        assert_eq!(cuando(1), "ayer");
        assert_eq!(cuando(13), "hace 13 días");
        assert_eq!(cuando(-1), "mañana");
        assert_eq!(cuando(-5), "en 5 días");
    }

    #[test]
    fn porcentaje_con_espacio() {
        // Espacio duro: el número y el signo nunca se separan al partir la línea.
        assert_eq!(pct_texto(8), "8\u{a0}%");
    }

    #[test]
    fn el_umbral_se_dice_en_semanas() {
        assert_eq!(texto_umbral(7), "1 semana");
        assert_eq!(texto_umbral(14), "2 semanas");
        assert_eq!(texto_umbral(21), "3 semanas");
        assert_eq!(texto_umbral(10), "10 días");
    }

    #[test]
    fn el_resumen_concuerda_en_numero() {
        assert_eq!(
            resumen_frios(0, 14),
            "Nadie lleva 2 semanas o más sin responder."
        );
        assert_eq!(
            resumen_frios(1, 14),
            "1 cliente lleva 2 semanas o más sin responder."
        );
        assert_eq!(
            resumen_frios(2, 7),
            "2 clientes llevan 1 semana o más sin responder."
        );
    }

    #[test]
    fn el_tono_sube_con_los_dias_de_silencio() {
        assert_eq!(tono_por_silencio(13), Tono::Neutro);
        assert_eq!(tono_por_silencio(14), Tono::Atencion);
        assert_eq!(tono_por_silencio(19), Tono::Atencion);
        assert_eq!(tono_por_silencio(21), Tono::Riesgo);
    }

    #[test]
    fn la_revision_sale_de_las_listas_de_ids() {
        let si = lista(&["a1"]);
        let no = lista(&["a2"]);
        assert_eq!(revision_de(&si, &no, "a1"), Revision::Aprobada);
        assert_eq!(revision_de(&si, &no, "a2"), Revision::Descartada);
        assert_eq!(revision_de(&si, &no, "a3"), Revision::Pendiente);
        assert_eq!(revision_de(&si, &lista(&["a1"]), "a1"), Revision::Aprobada);
    }

    #[test]
    fn agregar_y_quitar_ids_devuelve_listas_nuevas() {
        let base = lista(&["a1"]);
        assert_eq!(con_id(&base, "a2"), lista(&["a1", "a2"]));
        assert_eq!(con_id(&base, "a1"), lista(&["a1"]));
        assert_eq!(sin_id(&lista(&["a1", "a2"]), "a1"), lista(&["a2"]));
        assert_eq!(sin_id(&base, "zz"), lista(&["a1"]));
        assert_eq!(base, lista(&["a1"]));
    }

    #[test]
    fn el_resultado_dice_que_el_envio_es_tuyo() {
        assert_eq!(
            texto_resultado(&accion(TipoAccion::BorradorCorreo, None)),
            "Quedó en tus borradores de Gmail. Tú lo envías."
        );
        assert_eq!(
            texto_resultado(&accion(TipoAccion::BorradorWhatsApp, None)),
            "Quedó listo en WhatsApp. Tú lo envías."
        );
        assert_eq!(
            texto_resultado(&accion(
                TipoAccion::PedirAprobacion,
                Some("Martín (finanzas)")
            )),
            "Quedó en la Bandeja de Martín (finanzas). Espera su sí."
        );
        assert_eq!(
            texto_resultado(&accion(TipoAccion::PedirAprobacion, None)),
            "Quedó en la Bandeja de quien decide. Espera su sí."
        );
        assert_eq!(
            texto_resultado(&accion(TipoAccion::AgendarLlamada, None)),
            "La llamada quedó en tu Calendar."
        );
    }

    #[test]
    fn el_id_de_persona_se_vuelve_nombre_legible() {
        let personas = vec![
            Persona {
                id: "martin".to_string(),
                nombre: "Martín".to_string(),
                rol: "Finanzas".to_string(),
                area: Area::Finanzas,
            },
            Persona {
                id: "diego".to_string(),
                nombre: "Diego".to_string(),
                rol: "Operaciones".to_string(),
                area: Area::Operaciones,
            },
        ];
        let original = accion(TipoAccion::PedirAprobacion, Some("martin"));
        let nueva = con_nombre_de_persona(original.clone(), &personas);
        assert_eq!(nueva.requiere_si_de.as_deref(), Some("Martín (finanzas)"));
        assert_eq!(original.requiere_si_de.as_deref(), Some("martin"));
        let otra = con_nombre_de_persona(
            accion(TipoAccion::PedirAprobacion, Some("diego")),
            &personas,
        );
        assert_eq!(otra.requiere_si_de.as_deref(), Some("Diego"));
        let ya_legible =
            con_nombre_de_persona(accion(TipoAccion::PedirAprobacion, Some("Zoe")), &personas);
        assert_eq!(ya_legible.requiere_si_de.as_deref(), Some("Zoe"));
        assert_eq!(
            con_nombre_de_persona(accion(TipoAccion::BorradorCorreo, None), &personas)
                .requiere_si_de,
            None
        );
    }

    #[test]
    fn sin_correo_quita_el_email_entre_menores_y_mayores() {
        assert_eq!(
            sin_correo("Elena Prada <gerencia@miradorandino.co>"),
            "Elena Prada"
        );
        assert_eq!(sin_correo("Martín (finanzas)"), "Martín (finanzas)");
        assert_eq!(sin_correo("  Paula Ríos  "), "Paula Ríos");
    }

    #[test]
    fn el_primer_nombre_es_la_primera_palabra() {
        assert_eq!(primer_nombre("Elena Prada"), "Elena");
        assert_eq!(primer_nombre("Paula"), "Paula");
        assert_eq!(primer_nombre("  Martín Rey "), "Martín");
    }

    #[test]
    fn el_archivo_no_tiene_rayas_largas_ni_colores_fijos() {
        let fuente = include_str!("enfriandose.rs");
        assert!(!fuente.contains('\u{2014}'));
        for patron in [["rg", "b("], ["hs", "l("]] {
            assert!(!fuente.contains(&patron.concat()));
        }
    }
}

#[cfg(test)]
mod pruebas_a15 {
    use super::*;

    #[test]
    fn el_resumen_compacto_cabe_en_una_linea_con_cantidad_y_valor() {
        assert_eq!(
            resumen_compacto(3, 24_500_000),
            "3 en silencio · $24.500.000 en juego"
        );
        assert_eq!(
            resumen_compacto(1, 900_000),
            "1 en silencio · $900.000 en juego"
        );
    }

    #[test]
    fn sin_valor_en_juego_solo_dice_cuantos_y_no_tiene_raya_larga() {
        assert_eq!(resumen_compacto(2, 0), "2 en silencio");
        assert!(!resumen_compacto(2, 5_000_000).contains('\u{2014}'));
    }
}

#[cfg(test)]
mod pruebas_a38 {
    use super::*;

    #[test]
    fn al_deshacer_el_foco_vuelve_al_boton_restituido_y_en_ningun_otro_cambio() {
        use super::{DestinoFoco, foco_al_cambiar_revision};
        use Revision::{Aprobada, Descartada, Pendiente};
        assert_eq!(
            foco_al_cambiar_revision(Descartada, Pendiente, false),
            DestinoFoco::BotonDeLaFila
        );
        // Si la página maneja su propio foco (/descuento lo lleva a "Lo que sigue"), la fila no
        // compite con ella.
        // Al descartar, el panel se cierra y el botón de abrir ya no existe: el foco va a "Deshacer".
        assert_eq!(
            foco_al_cambiar_revision(Pendiente, Descartada, false),
            DestinoFoco::BotonDeLaFila
        );
        // Al aprobar no queda botón en la fila: el foco va al mensaje de lo que pasó.
        assert_eq!(
            foco_al_cambiar_revision(Pendiente, Aprobada, false),
            DestinoFoco::MensajeDeLaFila
        );
        // Si la página maneja su propio foco (/descuento lo lleva a "Lo que sigue"), la fila no
        // compite con ella, sea cual sea el cambio.
        for (antes, ahora) in [
            (Pendiente, Descartada),
            (Pendiente, Aprobada),
            (Descartada, Pendiente),
        ] {
            assert_eq!(
                foco_al_cambiar_revision(antes, ahora, true),
                DestinoFoco::Ninguno,
                "{antes:?} a {ahora:?} con foco en la pagina"
            );
        }
        for (antes, ahora) in [
            (Pendiente, Pendiente),
            (Descartada, Descartada),
            (Aprobada, Aprobada),
        ] {
            assert_eq!(
                foco_al_cambiar_revision(antes, ahora, false),
                DestinoFoco::Ninguno,
                "{antes:?} a {ahora:?}"
            );
        }
    }

    fn codigo_de_la_fila() -> &'static str {
        let fuente = include_str!("enfriandose.rs");
        fuente.split("#[cfg(test)]").next().unwrap_or_default()
    }

    #[test]
    fn enfocar_en_la_fila_no_entra_en_panico_si_la_fila_ya_no_existe() {
        let codigo = codigo_de_la_fila();
        let funcion = codigo
            .split("fn enfocar_en_la_fila")
            .nth(1)
            .and_then(|s| s.split("/// Botón que abre").next())
            .unwrap_or_default();
        assert!(!funcion.is_empty(), "existe enfocar_en_la_fila");
        assert!(
            funcion.contains("try_get_untracked"),
            "el NodeRef puede estar destruido tras un cambio de ruta"
        );
        assert!(
            !funcion.contains(".get_untracked()"),
            "get_untracked entra en pánico con un NodeRef destruido"
        );
    }

    #[test]
    fn el_mensaje_de_la_fila_puede_recibir_el_foco() {
        let codigo = codigo_de_la_fila();
        let componente = codigo
            .split("fn AccionRevisable")
            .nth(1)
            .and_then(|s| s.split("// ----").next())
            .unwrap_or_default();
        assert!(
            componente.contains("tabindex=\"-1\""),
            "el span role=status se enfoca por código al aprobar"
        );
    }

    #[test]
    fn un_paso_en_reposo_no_lleva_texto_vivo_y_resuelto_dice_lo_que_paso() {
        let resultado = "Quedó en la Bandeja de Sofía.";
        assert_eq!(mensaje_del_paso(Revision::Pendiente, resultado), None);
        assert_eq!(
            mensaje_del_paso(Revision::Aprobada, resultado),
            Some((resultado.to_string(), Tono::Bien))
        );
        assert_eq!(
            mensaje_del_paso(Revision::Descartada, resultado),
            Some((MENSAJE_DESCARTADO.to_string(), Tono::Neutro))
        );
        assert_eq!(MENSAJE_DESCARTADO, "Lo descartaste. No salió nada.");
        assert!(!MENSAJE_DESCARTADO.contains('\u{2014}'));
    }

    #[test]
    fn la_accion_revisable_solo_anuncia_su_mensaje_corto() {
        let fuente = include_str!("enfriandose.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        let componente = sin_pruebas
            .split("fn AccionRevisable")
            .nth(1)
            .and_then(|s| s.split("// ----").next())
            .unwrap_or_default();
        assert!(!componente.is_empty());
        assert!(
            !componente.contains("aria-live"),
            "el contenedor de botones y tarjetas no es region viva"
        );
        assert_eq!(
            componente.matches("role=\"status\"").count(),
            1,
            "una sola region viva: el mensaje corto, montado desde el principio"
        );
    }
}
