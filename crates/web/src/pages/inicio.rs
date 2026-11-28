//! /inicio: el Home de Mycelium para Sofía. La Bandeja del día, lo que viene hoy, los números
//! del mes y la entrada a los tres casos de todos los días.
//!
//! Aquí también vive la lógica de aprobación (Aprobacion, FilaAccion, PanelDeAccion y AvisoAccion)
//! que reutiliza /preguntale, para que aprobar algo se comporte igual en las dos pantallas.

use std::time::Duration;

use leptos::{html, prelude::*};
use memoria::fecha::{Fecha, HOY};
use memoria::formato::pct_texto;
use memoria::model::{Accion, Area, Cita, Corpus, Etapa, Nivel, ReglaCompartir, TipoAccion, Tono};
use memoria::motor;
use memoria::permisos::nivel_para;

use crate::components::{
    AppShell, Avatar, ChipFuente, Cifra, Encabezado, Estado, PanelAprobacion, Tarjeta,
    TextoConCodigos,
};
use crate::estado::EstadoApp;

use super::descuento::{CAMBIA_EL_NIVEL, MARTIN_NO_COMPARTE, SalidaCartera, salida_de_cartera};

/// Un cliente sin respuesta hace al menos este número de días cuenta como "se enfría".
const DIAS_FRIO: i64 = 14;
/// Último día de noviembre, para "faltan N días" de la meta de ventas.
const CIERRE_DE_MES: Fecha = Fecha::new(2026, 11, 30);
/// De dónde salen las cifras del mes (pie de los KPIs en el Home de Mycelium).
const FUENTE_KPIS: &str = "Mane · actualizado hoy, 6:00";
/// Detalle de la cita que el motor usa para la voz de Sofía en los borradores.
const VOZ_DE_SOFIA: &str = "Tu forma de escribir";
/// Espera antes de mover el foco al aviso: deja que el panel termine de cerrarse y devuelva el suyo.
const ESPERA_FOCO: Duration = Duration::from_millis(80);

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas nativas)
// ---------------------------------------------------------------------------

/// En qué punto está una acción de la Bandeja.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoFila {
    Pendiente,
    Aprobada,
    Descartada,
}

/// Una lista nueva con el id añadido (sin repetirlo).
fn con_id(lista: &[String], id: &str) -> Vec<String> {
    let mut nueva = sin_id(lista, id);
    nueva.push(id.to_string());
    nueva
}

/// Una lista nueva sin ese id.
fn sin_id(lista: &[String], id: &str) -> Vec<String> {
    lista.iter().filter(|x| x.as_str() != id).cloned().collect()
}

/// Estado de una acción según lo que Sofía ya aprobó o descartó.
pub fn estado_fila(id: &str, aprobadas: &[String], descartadas: &[String]) -> EstadoFila {
    if aprobadas.iter().any(|x| x == id) {
        return EstadoFila::Aprobada;
    }
    if descartadas.iter().any(|x| x == id) {
        return EstadoFila::Descartada;
    }
    EstadoFila::Pendiente
}

/// Ids de las acciones que siguen esperando el sí, en el orden de la Bandeja.
pub fn ids_pendientes(
    acciones: &[Accion],
    aprobadas: &[String],
    descartadas: &[String],
) -> Vec<String> {
    acciones
        .iter()
        .filter(|a| estado_fila(&a.id, aprobadas, descartadas) == EstadoFila::Pendiente)
        .map(|a| a.id.clone())
        .collect()
}

/// "3 cosas esperan tu sí." con singular y plural.
fn texto_pendientes(n: usize) -> String {
    match n {
        0 => "No queda nada por aprobar.".to_string(),
        1 => "1 cosa espera tu sí.".to_string(),
        _ => format!("{n} cosas esperan tu sí."),
    }
}

/// Nombre de la persona que decide (la acción guarda su id, por ejemplo "martin").
pub fn nombre_dueno(c: &Corpus, id: &str) -> String {
    if let Some(p) = c.personas.iter().find(|p| p.id == id) {
        return p.nombre.clone();
    }
    let mut letras = id.chars();
    match letras.next() {
        Some(primera) => primera.to_uppercase().chain(letras).collect(),
        None => "quien decide".to_string(),
    }
}

/// Canal de la acción, en una o dos palabras.
fn canal(tipo: TipoAccion) -> &'static str {
    match tipo {
        TipoAccion::BorradorCorreo => "Correo",
        TipoAccion::BorradorWhatsApp => "WhatsApp",
        TipoAccion::PedirAprobacion => "Bandeja",
        TipoAccion::AgendarLlamada => "Llamada",
    }
}

/// La fuente que se muestra en la fila. "Tu forma de escribir" (la voz de Sofía) va primera en los
/// borradores pero no dice de qué trata el mensaje: se prefiere la primera fuente que sí lo dice.
pub fn fuente_principal(citas: &[Cita]) -> Option<&Cita> {
    citas
        .iter()
        .find(|c| !c.detalle.starts_with(VOZ_DE_SOFIA))
        .or(citas.first())
}

/// El nombre del destinatario sin su correo: "Paula Ríos <compras@x.co>" queda "Paula Ríos".
fn nombre_visible(para: &str) -> &str {
    para.split('<').next().unwrap_or(para).trim()
}

/// Segunda línea de una fila: quién la preparó y para quién.
pub fn subtitulo_accion(a: &Accion, dueno: &str) -> String {
    let para = nombre_visible(&a.para);
    match a.tipo {
        TipoAccion::PedirAprobacion => format!("{} · Pide el sí de {dueno}", a.agente),
        TipoAccion::AgendarLlamada => format!("{} · Llamada con {para}", a.agente),
        tipo => format!("{} · {} para {para}", a.agente, canal(tipo)),
    }
}

/// Qué pasó con la acción aprobada, para la fila.
pub fn resultado_aprobado(a: &Accion, dueno: &str) -> (String, Tono) {
    match a.tipo {
        TipoAccion::BorradorCorreo => {
            ("Borrador en tu Gmail. Tú lo envías".to_string(), Tono::Bien)
        }
        TipoAccion::BorradorWhatsApp => ("Listo en WhatsApp. Tú lo envías".to_string(), Tono::Bien),
        TipoAccion::PedirAprobacion => (format!("Esperando el sí de {dueno}"), Tono::Atencion),
        TipoAccion::AgendarLlamada => ("Llamada en tu Calendar".to_string(), Tono::Bien),
    }
}

/// Aviso que se anuncia al aprobar.
pub fn aviso_aprobacion(a: &Accion, dueno: &str) -> String {
    match a.tipo {
        TipoAccion::BorradorCorreo => {
            "Listo. El borrador quedó en tu Gmail. Tú lo envías.".to_string()
        }
        TipoAccion::BorradorWhatsApp => {
            "Listo. El mensaje quedó preparado en WhatsApp. Tú lo envías.".to_string()
        }
        TipoAccion::PedirAprobacion => format!("Listo. Lo mandé a la Bandeja de {dueno}."),
        TipoAccion::AgendarLlamada => "Listo. Dejé la llamada en tu Calendar.".to_string(),
    }
}

/// Frase de la tarjeta "Clientes que se enfrían", con el conteo real si lo hay.
fn texto_frios(n: usize) -> String {
    match n {
        0 => "Mira a quién le escribimos y no contestó.".to_string(),
        1 => "1 cliente lleva más de dos semanas sin responder.".to_string(),
        _ => format!("{n} clientes llevan más de dos semanas sin responder."),
    }
}

/// La acción para mostrar en el panel: "requiere_si_de" trae el id de la persona ("martin") y el
/// panel lo pone en el botón ("Mandar a la Bandeja de martin"), así que se cambia por su nombre.
/// Es una copia: la acción abierta y su id no cambian. Se puede quitar si W1 o A12 lo resuelven.
pub fn con_nombre_del_dueno(accion: Accion, c: &Corpus) -> Accion {
    let requiere_si_de = accion
        .requiere_si_de
        .as_deref()
        .map(|id| nombre_dueno(c, id));
    Accion {
        requiere_si_de,
        ..accion
    }
}

/// Un evento de hoy en el Calendar, con su cita.
#[derive(Clone, Debug, PartialEq)]
pub struct Evento {
    pub titulo: String,
    pub detalle: String,
    pub cita: Cita,
}

/// Lo que hay hoy en el Calendar, leído del corpus.
pub fn agenda_de_hoy(c: &Corpus, hoy: Fecha) -> Vec<Evento> {
    c.registros
        .iter()
        .filter(|r| r.fuente == memoria::model::Fuente::Calendar && r.fecha == hoy)
        .map(|r| Evento {
            titulo: r.titulo.clone(),
            detalle: r.cuerpo.clone(),
            cita: Cita {
                registro_id: r.id.clone(),
                fuente: r.fuente,
                ubicacion: r.ubicacion.clone(),
                detalle: String::new(),
            },
        })
        .collect()
}

/// Cliente al que lleva "Preparar visita": el de mayor valor en negociación; si no hay, el primero.
pub fn id_para_visita(c: &Corpus) -> Option<String> {
    c.clientes
        .iter()
        .filter(|x| x.etapa == Etapa::Negociacion)
        .max_by_key(|x| x.valor)
        .or(c.clientes.first())
        .map(|x| x.id.clone())
}

/// Un número del mes: etiqueta, valor, nota con su estado.
#[derive(Clone, Debug, PartialEq)]
pub struct Indicador {
    pub etiqueta: &'static str,
    pub valor: &'static str,
    pub nota: String,
    pub tono: Tono,
    /// A dónde lleva el botón corto de la tarjeta, si hay algo que hacer allí.
    pub enlace: Option<&'static str>,
}

/// Pedidos a tiempo del mes, con espacio duro antes del signo.
const PEDIDOS_A_TIEMPO: &str = "96\u{a0}%";
/// En lugar de la cifra de cartera vencida cuando Finanzas no la comparte con Ventas.
const SIN_CARTERA_VALOR: &str = "Finanzas aún no la comparte";
const SIN_CARTERA_NOTA: &str = "Pídele el sí a Martín en Permisos.";
/// El botón corto de la tarjeta de cartera cerrada: lleva a Permisos, donde se pide o se cambia.
const RUTA_PERMISOS: &str = "/permisos";
const TEXTO_BOTON_PERMISOS: &str = "Ir a Permisos";
/// Lo que Ventas lee de la cartera de Finanzas, para emparejar con `nivel_para`.
const DATO_CARTERA: &str = "cartera";

/// Los pedidos a Martín de la Bandeja nacen con este prefijo de id (ver `motor::bandeja`).
const PREFIJO_PEDIDO_A_MARTIN: &str = "acc-pedido-martin-";

/// Dónde se revisa el pedido a Martín por la cartera cerrada, y cómo se llama el enlace.
const RUTA_DESCUENTO: &str = "/descuento";
const TEXTO_ENLACE_PEDIDO: &str = "Ver pedido en Descuentos";
/// Lo que se lee en el botón; el nombre completo de arriba va en aria-label.
const TEXTO_VISIBLE_ENLACE_PEDIDO: &str = "Ver pedido";

fn es_pedido_a_martin(accion: &Accion) -> bool {
    accion.id.starts_with(PREFIJO_PEDIDO_A_MARTIN)
}

fn cartera_abierta(reglas: &[ReglaCompartir]) -> bool {
    nivel_para(reglas, Area::Finanzas, Area::Ventas, DATO_CARTERA) != Nivel::Nunca
}

/// La Bandeja que ve Sofía según lo que Finanzas comparte. Con la cartera aprobada ella misma ve
/// quién está al día, así que el pedido "Pide el sí de Martín" sobre la cartera ya no tiene
/// sentido y se retira (el descuento se revisa en /descuento). Con la cartera cerrada solo se
/// queda mientras Martín todavía puede decir que sí; si rechazó la regla o el nivel es Nunca, pedirlo
/// de nuevo no abre nada y también se retira. Lista nueva; la original no cambia.
pub fn bandeja_segun_cartera(acciones: &[Accion], reglas: &[ReglaCompartir]) -> Vec<Accion> {
    let se_queda_el_pedido =
        !cartera_abierta(reglas) && salida_de_cartera(reglas) == SalidaCartera::PedirAqui;
    acciones
        .iter()
        .filter(|a| se_queda_el_pedido || !es_pedido_a_martin(a))
        .cloned()
        .collect()
}

/// Con la cartera cerrada el pedido a Martín no se aprueba aquí (el sí nunca llegaría): lleva a
/// /descuento, donde se pide y se espera. Con la cartera abierta, o en cualquier otra acción, None.
fn enlace_de_pedido(accion: &Accion, reglas: &[ReglaCompartir]) -> Option<&'static str> {
    (es_pedido_a_martin(accion) && !cartera_abierta(reglas)).then_some(RUTA_DESCUENTO)
}

/// La tarjeta de cartera vencida según lo que Finanzas comparte: sin permiso no hay cifra ni
/// meta, con resumen la cifra y la meta, y con la cartera completa también el cambio del mes.
/// Con la cartera cerrada la nota sigue a lo que dijo Martín: si ya dijo que no, no se le pide
/// otra vez ni se manda a Permisos desde aquí. Es decisión de producto: Inicio no insiste cuando
/// Martín ya dijo que no; el camino sigue abierto en el menú Permisos (allí está "Volver a pedirlo").
fn indicador_cartera(nivel: Nivel, salida: SalidaCartera) -> Indicador {
    let etiqueta = "Cartera vencida";
    match nivel {
        Nivel::Nunca => {
            let (nota, enlace) = match salida {
                SalidaCartera::Rechazada => (MARTIN_NO_COMPARTE, None),
                SalidaCartera::EnNunca => (CAMBIA_EL_NIVEL, Some(RUTA_PERMISOS)),
                SalidaCartera::PedirAqui | SalidaCartera::Otro => {
                    (SIN_CARTERA_NOTA, Some(RUTA_PERMISOS))
                }
            };
            Indicador {
                etiqueta,
                valor: SIN_CARTERA_VALOR,
                nota: nota.to_string(),
                tono: Tono::Neutro,
                enlace,
            }
        }
        Nivel::SoloResumen => Indicador {
            etiqueta,
            valor: "$38M",
            nota: "Meta por debajo de $15M".to_string(),
            tono: Tono::Riesgo,
            enlace: None,
        },
        Nivel::Completo => Indicador {
            etiqueta,
            valor: "$38M",
            nota: "Meta por debajo de $15M, +$9M vs. octubre".to_string(),
            tono: Tono::Riesgo,
            enlace: None,
        },
    }
}

/// Los tres números del mes del Home de Mycelium (material de Mycelium, p. 3). La cartera
/// vencida depende de lo que Finanzas comparte con Ventas.
pub fn indicadores(hoy: Fecha, reglas: &[ReglaCompartir]) -> Vec<Indicador> {
    let faltan = hoy.dias_hasta(CIERRE_DE_MES).max(0);
    let dias = if faltan == 1 {
        "1 día".to_string()
    } else {
        format!("{faltan} días")
    };
    vec![
        Indicador {
            etiqueta: "Ventas de noviembre",
            valor: "$412M",
            nota: format!("Meta $450M, faltan {dias}"),
            tono: Tono::Atencion,
            enlace: None,
        },
        indicador_cartera(
            nivel_para(reglas, Area::Finanzas, Area::Ventas, DATO_CARTERA),
            salida_de_cartera(reglas),
        ),
        Indicador {
            etiqueta: "Pedidos a tiempo",
            valor: PEDIDOS_A_TIEMPO,
            nota: format!("Meta {}, +2 puntos vs. octubre", pct_texto(95)),
            tono: Tono::Bien,
            enlace: None,
        },
    ]
}

// ---------------------------------------------------------------------------
// Aprobación compartida (Inicio y Pregúntale)
// ---------------------------------------------------------------------------

/// Mensaje que se anuncia después de aprobar o descartar.
#[derive(Clone, Debug, PartialEq)]
pub struct Aviso {
    pub texto: String,
}

/// Manejador compartido: qué acción está abierta en el panel, el último aviso y el foco.
/// Aprobar y descartar escriben en EstadoApp, así que las dos pantallas ven lo mismo.
#[derive(Clone, Copy)]
pub struct Aprobacion {
    pub estado: EstadoApp,
    pub abierta: RwSignal<Option<Accion>>,
    pub aviso: RwSignal<Option<Aviso>>,
    pub foco: NodeRef<html::Div>,
}

impl Aprobacion {
    pub fn nueva() -> Self {
        Self {
            estado: EstadoApp::usar(),
            abierta: RwSignal::new(None),
            aviso: RwSignal::new(None),
            foco: NodeRef::new(),
        }
    }

    fn dueno(&self, a: &Accion) -> String {
        let id = a.requiere_si_de.clone().unwrap_or_default();
        self.estado.corpus.with_value(|c| nombre_dueno(c, &id))
    }

    pub fn abrir(&self, accion: Accion) {
        self.abierta.set(Some(accion));
    }

    pub fn cerrar(&self) {
        self.abierta.set(None);
    }

    /// Lleva el foco al aviso: la fila que abrió el panel pudo cambiar y el foco se perdería.
    fn enfocar_aviso(&self) {
        let foco = self.foco;
        set_timeout(
            move || {
                if let Some(el) = foco.try_get_untracked().flatten() {
                    let _ = el.focus();
                }
            },
            ESPERA_FOCO,
        );
    }

    pub fn aprobar(&self, id: String) {
        let accion = self.abierta.get_untracked().filter(|a| a.id == id);
        let texto = accion
            .map(|a| aviso_aprobacion(&a, &self.dueno(&a)))
            .unwrap_or_else(|| "Listo.".to_string());
        self.estado
            .acciones_aprobadas
            .update(|v| *v = con_id(v, &id));
        self.estado
            .acciones_descartadas
            .update(|v| *v = sin_id(v, &id));
        self.aviso.set(Some(Aviso { texto }));
        self.abierta.set(None);
        self.enfocar_aviso();
    }

    pub fn descartar(&self, id: String) {
        self.estado
            .acciones_descartadas
            .update(|v| *v = con_id(v, &id));
        self.estado
            .acciones_aprobadas
            .update(|v| *v = sin_id(v, &id));
        self.aviso.set(Some(Aviso {
            texto: "Lo descarté. Puedes recuperarlo desde su fila.".to_string(),
        }));
        self.abierta.set(None);
        self.enfocar_aviso();
    }

    pub fn recuperar(&self, id: String) {
        self.estado
            .acciones_descartadas
            .update(|v| *v = sin_id(v, &id));
        self.aviso.set(Some(Aviso {
            texto: "Volvió a tu Bandeja.".to_string(),
        }));
    }
}

/// Panel de aprobación de la acción abierta (nada si no hay ninguna).
#[component]
pub fn PanelDeAccion(ap: Aprobacion) -> impl IntoView {
    move || {
        ap.abierta.get().map(|accion| {
            let accion = ap
                .estado
                .corpus
                .with_value(|c| con_nombre_del_dueno(accion, c));
            view! {
                <PanelAprobacion
                    accion=accion
                    al_aprobar=Callback::new(move |id: String| ap.aprobar(id))
                    al_descartar=Callback::new(move |id: String| ap.descartar(id))
                    al_cerrar=Callback::new(move |_| ap.cerrar())
                />
            }
        })
    }
}

/// Región que anuncia el resultado de aprobar o descartar. Recibe el foco al cerrar el panel.
#[component]
pub fn AvisoAccion(ap: Aprobacion) -> impl IntoView {
    view! {
        <div role="status" aria-live="polite" tabindex="-1" node_ref=ap.foco>
            {move || {
                ap.aviso
                    .get()
                    .map(|a| view! { <p class="tarjeta-plana texto">{a.texto}</p> })
            }}
        </div>
    }
}

/// Nombre accesible del botón "Ver": dice de qué borrador habla, porque hay uno por fila.
fn nombre_boton_ver(asunto: &str) -> String {
    format!("Ver: {asunto}")
}

/// Una acción de la Bandeja: honguito, qué es, de dónde salió y el botón para verla.
/// "destacada" marca la primera pendiente: es el botón principal de la pantalla.
#[component]
pub fn FilaAccion(
    accion: Accion,
    ap: Aprobacion,
    #[prop(optional, into)] destacada: Signal<bool>,
) -> impl IntoView {
    let dueno = ap.dueno(&accion);
    let subtitulo = subtitulo_accion(&accion, &dueno);
    let primera = fuente_principal(&accion.fuentes).cloned();
    let otras = accion.fuentes.len().saturating_sub(1);
    let nombre_boton = nombre_boton_ver(&accion.asunto);
    let id = accion.id.clone();
    let estado = ap.estado;
    let situacion = {
        let id = id.clone();
        Memo::new(move |_| {
            estado.acciones_aprobadas.with(|ap| {
                estado
                    .acciones_descartadas
                    .with(|de| estado_fila(&id, ap, de))
            })
        })
    };
    let para_resultado = accion.clone();
    let para_abrir = accion.clone();
    let id_recuperar = id.clone();
    let resultado = move || match situacion.get() {
        EstadoFila::Pendiente => ().into_any(),
        EstadoFila::Aprobada => {
            let (texto, tono) = resultado_aprobado(&para_resultado, &dueno);
            view! { <Estado texto=texto tono=tono /> }.into_any()
        }
        EstadoFila::Descartada => {
            view! { <Estado texto="Descartada".to_string() tono=Tono::Neutro /> }.into_any()
        }
    };
    let enlace = estado
        .reglas
        .with_untracked(|r| enlace_de_pedido(&accion, r));
    let accion_fila = move || match situacion.get() {
        EstadoFila::Pendiente if enlace.is_some() => view! {
            <a
                class=move || {
                    if destacada.get() { "boton boton-primario" } else { "boton boton-secundario" }
                }
                href=RUTA_DESCUENTO
                aria-label=TEXTO_ENLACE_PEDIDO
            >
                {TEXTO_VISIBLE_ENLACE_PEDIDO}
            </a>
        }
        .into_any(),
        EstadoFila::Pendiente => {
            let a = para_abrir.clone();
            let nombre = nombre_boton.clone();
            view! {
                <button
                    type="button"
                    class=move || {
                        if destacada.get() { "boton boton-primario" } else { "boton boton-secundario" }
                    }
                    aria-label=nombre
                    aria-haspopup="dialog"
                    on:click=move |_| ap.abrir(a.clone())
                >
                    "Ver"
                </button>
            }
            .into_any()
        }
        EstadoFila::Descartada => {
            let id = id_recuperar.clone();
            view! {
                <button
                    type="button"
                    class="boton boton-fantasma"
                    on:click=move |_| ap.recuperar(id.clone())
                >
                    "Recuperar"
                </button>
            }
            .into_any()
        }
        EstadoFila::Aprobada => ().into_any(),
    };
    view! {
        <div class="fila" style="flex-wrap: wrap; align-items: flex-start">
            <Avatar nombre=accion.agente.clone() agente=true />
            <div class="fila-cuerpo">
                <span class="fila-titulo"><TextoConCodigos texto=accion.asunto.clone() /></span>
                <span class="fila-sub"><TextoConCodigos texto=subtitulo.clone() /></span>
                {resultado}
            </div>
            {accion_fila}
            <div class="fuentes" style="flex-basis: 100%">
                {primera.map(|c| view! { <ChipFuente cita=c /> })}
                {(otras > 0)
                    .then(|| {
                        let texto = if otras == 1 {
                            "y 1 fuente más".to_string()
                        } else {
                            format!("y {otras} fuentes más")
                        };
                        view! { <span class="texto-3">{texto}</span> }
                    })}
            </div>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Pantalla
// ---------------------------------------------------------------------------

/// Una cifra con su botón corto (44 px de alto) para lo que se puede hacer ya, en la misma tarjeta
/// de vidrio que las demás cifras.
#[component]
fn CifraConEnlace(k: Indicador, ruta: &'static str) -> impl IntoView {
    view! {
        <div class="tarjeta subir">
            <span class="etiqueta">{k.etiqueta}</span>
            <span class="cifra">{k.valor}</span>
            <Estado texto=k.nota tono=k.tono />
            <a class="boton boton-secundario" href=ruta>{TEXTO_BOTON_PERMISOS}</a>
        </div>
    }
}

#[component]
pub fn Inicio() -> impl IntoView {
    let ap = Aprobacion::nueva();
    let estado = ap.estado;
    // La Bandeja lee las reglas dentro del memo: si Martín aprueba la cartera en Permisos, cambia.
    let acciones = Memo::new(move |_| {
        estado.corpus.with_value(|c| {
            estado
                .reglas
                .with(|r| bandeja_segun_cartera(&motor::bandeja(c, HOY, r), r))
        })
    });
    let (agenda, visita) = estado
        .corpus
        .with_value(|c| (agenda_de_hoy(c, HOY), id_para_visita(c)));
    let frios = Memo::new(move |_| {
        estado.corpus.with_value(|c| {
            estado
                .reglas
                .with(|r| motor::clientes_enfriandose(c, HOY, DIAS_FRIO, r).len())
        })
    });
    let pendientes = Memo::new(move |_| {
        acciones.with(|lista| {
            estado.acciones_aprobadas.with(|ap| {
                estado
                    .acciones_descartadas
                    .with(|de| ids_pendientes(lista, ap, de))
            })
        })
    });
    let filas = move || {
        acciones
            .get()
            .into_iter()
            .map(|a| {
                let id = a.id.clone();
                let destacada = Signal::derive(move || pendientes.get().first() == Some(&id));
                view! { <FilaAccion accion=a ap=ap destacada=destacada /> }
            })
            .collect_view()
    };
    let resumen = move || {
        let n = pendientes.get().len();
        if acciones.with(Vec::is_empty) {
            return view! {
                <p class="texto-2">
                    "Tu Bandeja está vacía. Cuando un honguito prepare algo, aparece aquí para tu sí."
                </p>
            }
            .into_any();
        }
        if n == 0 {
            return view! { <Estado texto="Listo, Sofía. No queda nada por aprobar.".to_string() tono=Tono::Bien /> }
                .into_any();
        }
        view! { <p class="texto-2">{texto_pendientes(n)} " Nada sale sin tu sí."</p> }.into_any()
    };

    let sin_agenda = agenda.is_empty();
    let eventos = agenda
        .into_iter()
        .map(|e| {
            view! {
                <div class="pila">
                    <span class="fila-titulo"><TextoConCodigos texto=e.titulo.clone() /></span>
                    <p class="texto-2"><TextoConCodigos texto=e.detalle.clone() /></p>
                    <ChipFuente cita=e.cita />
                </div>
            }
        })
        .collect_view();
    // La cartera vencida lee las reglas: si Martín aprueba la cartera en Permisos, aparece la cifra.
    let kpis = move || {
        estado
            .reglas
            .with(|r| indicadores(HOY, r))
            .into_iter()
            .map(|k| match k.enlace {
                Some(ruta) => view! { <CifraConEnlace k=k ruta=ruta /> }.into_any(),
                None => view! { <Cifra valor=k.valor.to_string() etiqueta=k.etiqueta.to_string() nota=k.nota tono=k.tono /> }
                    .into_any(),
            })
            .collect_view()
    };
    let ruta_visita = visita
        .map(|id| format!("/visita/{id}"))
        .unwrap_or_else(|| "/enfriandose".to_string());
    let texto_frios = move || texto_frios(frios.get());

    view! {
        <AppShell>
            <Encabezado
                etiqueta=HOY.texto_largo()
                titulo="Buenas tardes, Sofía".to_string()
                bajada="Soy Celia. Tus honguitos dejaron todo listo para que decidas tú.".to_string()
            />
            <div class="dos-columnas">
                <Tarjeta titulo="Esto espera tu sí".to_string()>
                    {resumen} <AvisoAccion ap=ap /> <div>{filas}</div>
                </Tarjeta>
                <Tarjeta titulo="Hoy".to_string()>
                    {if sin_agenda {
                        view! { <p class="texto-2">"Hoy no tienes nada en el Calendar."</p> }.into_any()
                    } else {
                        eventos.into_any()
                    }}
                </Tarjeta>
            </div>
            <section class="pila" aria-labelledby="casos-titulo">
                <h2 class="titulo-m" id="casos-titulo">"Lo que vas a usar todos los días"</h2>
                <div class="rejilla">
                    <Tarjeta>
                        <h3 class="titulo-s">"Clientes que se enfrían"</h3>
                        <p class="texto-2">{texto_frios}</p>
                        <a class="boton boton-secundario" href="/enfriandose">"Ver clientes"</a>
                    </Tarjeta>
                    <Tarjeta>
                        <h3 class="titulo-s">"Preparar una visita"</h3>
                        <p class="texto-2">
                            "Truffle te deja listo quién decide, qué compran y qué proponer."
                        </p>
                        <a class="boton boton-secundario" href=ruta_visita>"Preparar visita"</a>
                    </Tarjeta>
                    <Tarjeta>
                        <h3 class="titulo-s">"Decidir un descuento"</h3>
                        <p class="texto-2">
                            "Cuando un cliente pide rebaja, cruzo su cartera, tus precios y lo que decidió el comité."
                        </p>
                        <a class="boton boton-secundario" href="/descuento">"Revisar descuento"</a>
                    </Tarjeta>
                </div>
                <p class="texto-3">
                    "¿Otra duda? Escríbela arriba o entra a " <a href="/preguntale" class="enlace-subrayado">"Pregúntale"</a>"."
                </p>
            </section>
            <section class="pila" aria-labelledby="kpis-titulo">
                <h2 class="titulo-m" id="kpis-titulo">"Cómo va el mes"</h2>
                <div class="rejilla">{kpis}</div>
                <p class="texto-3">{FUENTE_KPIS}</p>
            </section>
            <PanelDeAccion ap=ap />
        </AppShell>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use memoria::corpus::andina;
    use memoria::model::EstadoRegla;
    use memoria::permisos::{aprobar, reglas_propuestas};

    #[test]
    fn con_la_cartera_aprobada_la_bandeja_ya_no_pide_el_si_de_martin_por_ella() {
        let c = andina();
        let aprobada = cartera_aprobada();
        let completa = motor::bandeja(&c, HOY, &aprobada);
        assert!(
            completa
                .iter()
                .any(|a| a.id.starts_with(PREFIJO_PEDIDO_A_MARTIN))
        );
        let vista = bandeja_segun_cartera(&completa, &aprobada);
        assert!(
            !vista
                .iter()
                .any(|a| a.id.starts_with(PREFIJO_PEDIDO_A_MARTIN))
        );
        assert_eq!(vista.len() + 1, completa.len());
        let esperadas: Vec<&str> = completa
            .iter()
            .filter(|a| !a.id.starts_with(PREFIJO_PEDIDO_A_MARTIN))
            .map(|a| a.id.as_str())
            .collect();
        assert_eq!(
            vista.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            esperadas
        );
    }

    #[test]
    fn sin_la_cartera_aprobada_el_pedido_a_martin_se_queda() {
        let c = andina();
        let propuestas = reglas_propuestas();
        let bandeja = motor::bandeja(&c, HOY, &propuestas);
        assert_eq!(bandeja_segun_cartera(&bandeja, &propuestas), bandeja);
    }

    #[test]
    fn si_martin_no_va_a_abrir_la_cartera_el_pedido_se_retira() {
        // Rechazada, o aprobada en Nunca: pedir el sí otra vez no abre nada, es un callejón sin salida.
        let c = andina();
        for (estado, nivel) in [
            (EstadoRegla::Rechazada, Nivel::Completo),
            (EstadoRegla::Aprobada, Nivel::Nunca),
        ] {
            let reglas = cartera(estado, nivel);
            let con_pedido = motor::bandeja(&c, HOY, &reglas);
            assert!(
                con_pedido
                    .iter()
                    .any(|a| a.id.starts_with(PREFIJO_PEDIDO_A_MARTIN))
            );
            let vista = bandeja_segun_cartera(&con_pedido, &reglas);
            assert!(
                !vista
                    .iter()
                    .any(|a| a.id.starts_with(PREFIJO_PEDIDO_A_MARTIN)),
                "{estado:?} {nivel:?}"
            );
        }
    }

    #[test]
    fn con_la_cartera_cerrada_el_pedido_lleva_a_descuentos_y_no_a_un_panel_sin_salida() {
        let c = andina();
        let propuestas = reglas_propuestas();
        let pedido = motor::bandeja(&c, HOY, &propuestas)
            .into_iter()
            .find(|a| a.id.starts_with(PREFIJO_PEDIDO_A_MARTIN))
            .expect("pedido a Martín");
        assert_eq!(enlace_de_pedido(&pedido, &propuestas), Some("/descuento"));
        // Con la cartera abierta el panel es el de siempre.
        assert_eq!(enlace_de_pedido(&pedido, &cartera_aprobada()), None);
        // Los demás borradores nunca cambian de destino.
        let otro = accion("acc-borrador-1", TipoAccion::BorradorCorreo, None);
        assert_eq!(enlace_de_pedido(&otro, &propuestas), None);
        assert_eq!(TEXTO_ENLACE_PEDIDO, "Ver pedido en Descuentos");
        assert!(!TEXTO_ENLACE_PEDIDO.contains('\u{2014}'));
        // En el teléfono la fila tiene poco ancho: el texto visible es tan corto como los "Ver" de
        // las otras filas y el nombre completo va en aria-label.
        assert_eq!(TEXTO_VISIBLE_ENLACE_PEDIDO, "Ver pedido");
        assert!(TEXTO_VISIBLE_ENLACE_PEDIDO.chars().count() <= 12);
        // WCAG 2.5.3: el nombre accesible empieza por lo que se lee, para el control por voz.
        assert!(TEXTO_ENLACE_PEDIDO.starts_with(TEXTO_VISIBLE_ENLACE_PEDIDO));
        // Solo el código de la página, sin estas pruebas: si no, la prueba se encontraría a sí misma.
        let codigo = include_str!("inicio.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default();
        assert!(codigo.contains("aria-label=TEXTO_ENLACE_PEDIDO"));
    }

    /// Las reglas con la cartera de Finanzas ya aprobada por Martín.
    fn cartera_aprobada() -> Vec<ReglaCompartir> {
        aprobar(&reglas_propuestas(), "fin-ventas-cartera")
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn accion(id: &str, tipo: TipoAccion, requiere: Option<&str>) -> Accion {
        Accion {
            id: id.to_string(),
            tipo,
            agente: "Truffle".to_string(),
            para: "Paula Ríos".to_string(),
            asunto: "Asunto".to_string(),
            cuerpo: "Cuerpo".to_string(),
            fuentes: Vec::new(),
            requiere_si_de: requiere.map(str::to_string),
        }
    }

    #[test]
    fn con_id_no_repite_ni_muta_la_lista_original() {
        let original = ids(&["a"]);
        let nueva = con_id(&original, "b");
        assert_eq!(nueva, ids(&["a", "b"]));
        assert_eq!(con_id(&nueva, "b"), ids(&["a", "b"]));
        assert_eq!(original, ids(&["a"]));
    }

    #[test]
    fn sin_id_quita_solo_ese_id() {
        assert_eq!(sin_id(&ids(&["a", "b"]), "a"), ids(&["b"]));
        assert_eq!(sin_id(&ids(&["a"]), "z"), ids(&["a"]));
    }

    #[test]
    fn estado_de_la_fila_segun_lo_resuelto() {
        let ap = ids(&["a"]);
        let de = ids(&["d"]);
        assert_eq!(estado_fila("a", &ap, &de), EstadoFila::Aprobada);
        assert_eq!(estado_fila("d", &ap, &de), EstadoFila::Descartada);
        assert_eq!(estado_fila("x", &ap, &de), EstadoFila::Pendiente);
    }

    #[test]
    fn pendientes_conserva_el_orden_de_la_bandeja() {
        let acciones = vec![
            accion("1", TipoAccion::BorradorCorreo, None),
            accion("2", TipoAccion::BorradorWhatsApp, None),
            accion("3", TipoAccion::PedirAprobacion, Some("martin")),
        ];
        let pend = ids_pendientes(&acciones, &ids(&["1"]), &ids(&["3"]));
        assert_eq!(pend, ids(&["2"]));
        assert_eq!(ids_pendientes(&acciones, &[], &[]), ids(&["1", "2", "3"]));
    }

    #[test]
    fn texto_de_pendientes_singular_y_plural() {
        assert_eq!(texto_pendientes(0), "No queda nada por aprobar.");
        assert_eq!(texto_pendientes(1), "1 cosa espera tu sí.");
        assert_eq!(texto_pendientes(4), "4 cosas esperan tu sí.");
    }

    #[test]
    fn el_dueno_sale_del_corpus_y_si_no_se_capitaliza() {
        let c = andina();
        assert_eq!(nombre_dueno(&c, "martin"), "Martín");
        assert_eq!(nombre_dueno(&c, "nadie"), "Nadie");
        assert_eq!(nombre_dueno(&c, ""), "quien decide");
    }

    #[test]
    fn subtitulo_y_resultado_segun_el_tipo() {
        let correo = accion("1", TipoAccion::BorradorCorreo, None);
        assert_eq!(
            subtitulo_accion(&correo, "Martín"),
            "Truffle · Correo para Paula Ríos"
        );
        let wa = accion("2", TipoAccion::BorradorWhatsApp, None);
        assert_eq!(
            subtitulo_accion(&wa, "Martín"),
            "Truffle · WhatsApp para Paula Ríos"
        );
        let pedido = accion("3", TipoAccion::PedirAprobacion, Some("martin"));
        assert_eq!(
            subtitulo_accion(&pedido, "Martín"),
            "Truffle · Pide el sí de Martín"
        );
        assert_eq!(
            resultado_aprobado(&pedido, "Martín"),
            ("Esperando el sí de Martín".to_string(), Tono::Atencion)
        );
        assert_eq!(resultado_aprobado(&correo, "Martín").1, Tono::Bien);
    }

    #[test]
    fn el_panel_muestra_el_nombre_de_quien_decide_sin_tocar_el_id() {
        let c = andina();
        let pedido = accion("p", TipoAccion::PedirAprobacion, Some("martin"));
        let para_panel = con_nombre_del_dueno(pedido.clone(), &c);
        assert_eq!(para_panel.requiere_si_de.as_deref(), Some("Martín"));
        assert_eq!(para_panel.id, pedido.id);
        assert_eq!(pedido.requiere_si_de.as_deref(), Some("martin"));
        let correo = accion("c", TipoAccion::BorradorCorreo, None);
        assert_eq!(con_nombre_del_dueno(correo, &c).requiere_si_de, None);
    }

    #[test]
    fn el_aviso_nombra_a_quien_decide() {
        let pedido = accion("3", TipoAccion::PedirAprobacion, Some("martin"));
        assert_eq!(
            aviso_aprobacion(&pedido, "Martín"),
            "Listo. Lo mandé a la Bandeja de Martín."
        );
        let correo = accion("1", TipoAccion::BorradorCorreo, None);
        assert!(aviso_aprobacion(&correo, "Martín").contains("Tú lo envías"));
    }

    #[test]
    fn la_agenda_de_hoy_es_el_comite_con_su_fuente() {
        let c = andina();
        let agenda = agenda_de_hoy(&c, HOY);
        assert_eq!(agenda.len(), 1);
        assert_eq!(agenda[0].titulo, "Comité semanal");
        assert!(agenda[0].detalle.contains("4:00 p. m."));
        assert_eq!(
            agenda[0].cita.ubicacion,
            "Calendar > Comité semanal, 23 de noviembre"
        );
        assert!(agenda_de_hoy(&c, Fecha::new(2026, 11, 24)).is_empty());
    }

    #[test]
    fn la_visita_apunta_al_cliente_en_negociacion() {
        let c = andina();
        assert_eq!(id_para_visita(&c).as_deref(), Some("casa-verde"));
        let vacio = Corpus {
            clientes: Vec::new(),
            ..c
        };
        assert_eq!(id_para_visita(&vacio), None);
    }

    /// La regla de la cartera de Finanzas a Ventas, con el estado y el nivel que se pidan.
    fn cartera(estado: EstadoRegla, nivel: Nivel) -> Vec<ReglaCompartir> {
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
    fn los_indicadores_cuentan_los_dias_que_faltan() {
        let reglas = cartera_aprobada();
        let k = indicadores(HOY, &reglas);
        assert_eq!(k.len(), 3);
        assert_eq!(
            (k[0].valor, k[1].valor, k[2].valor),
            ("$412M", "$38M", "96\u{a0}%")
        );
        assert_eq!(k[0].nota, "Meta $450M, faltan 7 días");
        assert_eq!(k[2].nota, "Meta 95\u{a0}%, +2 puntos vs. octubre");
        assert!(
            indicadores(Fecha::new(2026, 11, 29), &reglas)[0]
                .nota
                .ends_with("faltan 1 día")
        );
        assert!(
            indicadores(Fecha::new(2026, 12, 5), &reglas)[0]
                .nota
                .ends_with("faltan 0 días")
        );
    }

    #[test]
    fn la_cartera_vencida_no_se_ve_sin_permiso() {
        let sin_permiso = [
            Vec::new(),
            reglas_propuestas(),
            cartera(EstadoRegla::Rechazada, Nivel::Completo),
            cartera(EstadoRegla::Aprobada, Nivel::Nunca),
            cartera(EstadoRegla::Propuesta, Nivel::Completo),
        ];
        for reglas in sin_permiso {
            let k = indicadores(HOY, &reglas);
            assert_eq!(k[1].etiqueta, "Cartera vencida");
            assert_eq!(k[1].valor, "Finanzas aún no la comparte");
            let texto = format!("{:?}", k[1]);
            for cifra in ["38M", "15M", "9M", "$"] {
                assert!(!texto.contains(cifra), "{cifra} en {texto}");
            }
            // Las otras dos cifras no dependen de Finanzas.
            assert_eq!((k[0].valor, k[2].valor), ("$412M", "96\u{a0}%"));
        }
    }

    #[test]
    fn la_nota_de_la_cartera_cerrada_sigue_a_lo_que_dijo_martin() {
        let nota = |reglas: &[ReglaCompartir]| indicadores(HOY, reglas)[1].nota.clone();
        // Todavía puede decir que sí: se le pide en Permisos.
        for reglas in [
            Vec::new(),
            reglas_propuestas(),
            cartera(EstadoRegla::Propuesta, Nivel::SoloResumen),
        ] {
            assert_eq!(nota(&reglas), "Pídele el sí a Martín en Permisos.");
        }
        // Ya dijo que no: no se le pide otra vez.
        assert_eq!(
            nota(&cartera(EstadoRegla::Rechazada, Nivel::Completo)),
            "Martín no comparte la cartera con Ventas."
        );
        assert_eq!(
            nota(&cartera(EstadoRegla::Rechazada, Nivel::Nunca)),
            "Martín no comparte la cartera con Ventas."
        );
        // El nivel es Nunca: aunque diga que sí, sigue cerrada hasta cambiarlo.
        for estado in [EstadoRegla::Propuesta, EstadoRegla::Aprobada] {
            assert_eq!(
                nota(&cartera(estado, Nivel::Nunca)),
                "Cambia el nivel de la cartera en Permisos."
            );
        }
    }

    #[test]
    fn la_tarjeta_cerrada_lleva_a_permisos_solo_si_hay_algo_que_hacer_ahi() {
        let enlace = |reglas: &[ReglaCompartir]| indicadores(HOY, reglas)[1].enlace;
        assert_eq!(enlace(&reglas_propuestas()), Some("/permisos"));
        assert_eq!(enlace(&Vec::new()), Some("/permisos"));
        assert_eq!(
            enlace(&cartera(EstadoRegla::Aprobada, Nivel::Nunca)),
            Some("/permisos")
        );
        // Martín ya dijo que no: no hay nada que pedir en Permisos.
        assert_eq!(
            enlace(&cartera(EstadoRegla::Rechazada, Nivel::Completo)),
            None
        );
        // Con la cifra a la vista no sobra ningún botón.
        assert_eq!(
            enlace(&cartera(EstadoRegla::Aprobada, Nivel::SoloResumen)),
            None
        );
        assert_eq!(indicadores(HOY, &reglas_propuestas())[0].enlace, None);
    }

    #[test]
    fn con_resumen_o_completo_la_cartera_vencida_muestra_la_cifra() {
        let resumen = indicadores(HOY, &cartera(EstadoRegla::Aprobada, Nivel::SoloResumen));
        assert_eq!(resumen[1].valor, "$38M");
        assert!(!resumen[1].nota.contains("$9M"), "{}", resumen[1].nota);
        let completo = indicadores(HOY, &cartera(EstadoRegla::Aprobada, Nivel::Completo));
        assert_eq!(completo[1].valor, "$38M");
        assert_eq!(
            completo[1].nota,
            "Meta por debajo de $15M, +$9M vs. octubre"
        );
        assert_eq!(completo[1].tono, Tono::Riesgo);
    }

    #[test]
    fn el_boton_ver_nombra_el_borrador() {
        assert_eq!(
            nombre_boton_ver("Precio para Casa Verde"),
            "Ver: Precio para Casa Verde"
        );
        let c = andina();
        for a in motor::bandeja(&c, HOY, &cartera_aprobada()) {
            let nombre = nombre_boton_ver(&a.asunto);
            assert!(
                nombre.starts_with("Ver: ") && nombre.ends_with(&a.asunto),
                "{nombre}"
            );
        }
    }

    #[test]
    fn la_fuente_de_la_fila_salta_la_voz_de_sofia() {
        let cita = |ubicacion: &str, detalle: &str| Cita {
            registro_id: "r".to_string(),
            fuente: memoria::model::Fuente::Gmail,
            ubicacion: ubicacion.to_string(),
            detalle: detalle.to_string(),
        };
        let voz = cita("Correo tuyo", "Tu forma de escribir");
        let tema = cita("Llamada con Paula", "minuto 14");
        assert_eq!(
            fuente_principal(&[voz.clone(), tema.clone()]).map(|c| c.ubicacion.as_str()),
            Some("Llamada con Paula")
        );
        assert_eq!(fuente_principal(std::slice::from_ref(&voz)), Some(&voz));
        assert_eq!(fuente_principal(&[]), None);
    }

    #[test]
    fn el_destinatario_se_muestra_sin_correo() {
        assert_eq!(
            nombre_visible("Paula Ríos <compras@hotelcasaverde.co>"),
            "Paula Ríos"
        );
        assert_eq!(nombre_visible("Hernán Quiroga"), "Hernán Quiroga");
    }

    #[test]
    fn la_bandeja_real_trae_borradores_con_fuente_y_un_pedido_a_martin() {
        let c = andina();
        let b = motor::bandeja(&c, HOY, &cartera_aprobada());
        assert!(b.len() >= 4);
        assert!(b.iter().all(|a| !a.fuentes.is_empty()));
        assert!(b.iter().all(|a| {
            fuente_principal(&a.fuentes).is_some_and(|c| !c.detalle.starts_with(VOZ_DE_SOFIA))
        }));
        assert!(
            b.iter()
                .any(|a| a.requiere_si_de.as_deref() == Some("martin"))
        );
        for a in &b {
            assert!(!subtitulo_accion(a, "Martín").contains('<'), "{}", a.id);
        }
        assert_eq!(
            motor::clientes_enfriandose(&c, HOY, DIAS_FRIO, &cartera_aprobada()).len(),
            2
        );
    }

    #[test]
    fn la_bandeja_sin_permiso_no_trae_cartera_y_con_permiso_si() {
        let c = andina();
        let texto = |reglas: &[ReglaCompartir]| format!("{:?}", motor::bandeja(&c, HOY, reglas));
        let sin = texto(&reglas_propuestas());
        assert!(
            !sin.contains("FAC-") && !sin.contains("acc-recordatorio"),
            "{sin}"
        );
        assert!(sin.contains("acc-pedido-martin-cafe-altura"));
        assert!(texto(&cartera_aprobada()).contains("FAC-1019"));
    }

    #[test]
    fn ningun_texto_de_la_pantalla_lleva_raya_larga() {
        let c = andina();
        let mut todo = String::new();
        for reglas in [Vec::new(), cartera_aprobada()] {
            for k in indicadores(HOY, &reglas) {
                todo.push_str(&format!("{k:?}"));
            }
        }
        for a in motor::bandeja(&c, HOY, &cartera_aprobada()) {
            todo.push_str(&subtitulo_accion(&a, "Martín"));
            todo.push_str(&aviso_aprobacion(&a, "Martín"));
            todo.push_str(&resultado_aprobado(&a, "Martín").0);
        }
        todo.push_str(&texto_frios(2));
        assert!(!todo.contains('\u{2014}'));
    }
}
